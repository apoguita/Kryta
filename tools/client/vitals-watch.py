"""Watch what the running client itself holds for the player's health and energy.

Why this exists
---------------
A capture shows what the server sent; it cannot show what the client did with it. On
this server the health and energy bars show on the first map and are gone after a map
change, while the messages that carry the numbers are the same on both loads
(docs/port/34-world-simulation.md, plan step 5). This tool reads the client's own
memory, twice a second, so the numbers the client holds can be compared across a map
change:

  * the player's agent (`AgentLiving`): hp, max_hp, hp_pips, energy, max_energy,
    energy_regen - what the 0x009F 41/42 and 0x00A2 43/44 messages write;
  * the world context's map-agent record for that agent (`MapAgent`, 0x34 bytes):
    cur_health, max_health, health_regen, cur_energy, max_energy, energy_regen;
  * the map, whether it is ready, the player's agent id and player number, morale, and the
    player party as the client holds it (party id, each player's login number and state).

  * the client's agent array, slot by slot (agent id, type and, for a living agent, its player
    number, login number, allegiance, team, level and numbers), the world context's player array
    (agent id and player number per slot) and the global holding the controlled agent's id.

Each line also carries `read_ms`, how long the reads took, so a stalled read shows as itself.

A line is written whenever any of these changes, and once every five seconds besides,
so a map change is visible as the moment the numbers move (or do not).

It only reads
-------------
It connects with `py4gw.connect(target, game_thread=False)`: no hook, no patch, no
listener (`Py4GW_Stealth/py4gw/client.py`, `connect`). Nothing is written to the
client. Finding the client, the 32-bit interpreter and the elevation check are the
sniffer's own (tools/client/sniff-capture.py), loaded from that file rather than
copied.

Nothing in a record is a name, so there is nothing to sanitise.

Usage
-----
    # until Ctrl+C, into the default file under recordings/client/feature/vitals/
    py tools/client/vitals-watch.py

    # a named file, sampling every quarter second
    py tools/client/vitals-watch.py --interval 0.25 --out recordings/client/feature/vitals/kryta-vitals-map-change.jsonl

Exit codes: 0 stopped, 2 not elevated or no 32-bit interpreter, 3 no client found.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import os
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parent.parent

#: A line every this many seconds even when nothing changed, so a quiet stretch is visibly quiet.
HEARTBEAT_SECONDS = 5.0


def load_sniffer():
    """The sniffer's module: its client discovery, 32-bit re-exec and defaults."""
    spec = importlib.util.spec_from_file_location("sniff_capture", HERE / "sniff-capture.py")
    if spec is None or spec.loader is None:
        raise SystemExit("tools/client/sniff-capture.py cannot be loaded beside this script")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def number(value):
    """A field as a plain number for JSON, rounded where it is a float."""
    if value is None:
        return None
    if isinstance(value, float):
        return round(value, 5)
    try:
        return int(value)
    except (TypeError, ValueError):
        try:
            return round(float(value), 5)
        except (TypeError, ValueError):
            return None


def guarded(read):
    """Run one read; a read the client cannot answer right now is recorded as its error."""
    try:
        return read()
    except Exception as exc:  # noqa: BLE001 - a map change makes reads fail for a moment
        return f"error: {type(exc).__name__}: {exc}"


def controlled_agent_id(client):
    """The world context's controlled character's agent id, read directly.

    Not `Player.GetAgentID`: that answers 0 unless `Player.IsPlayerLoaded`, which needs a party
    member whose login number is the player number and which is connected
    (`Py4GW_Stealth/py4gw/party.py`, `IsPlayerLoaded`). On this server that was never true, even on
    the first map where the bars showed (`kryta-vitals-map-change.jsonl`, the first run), so the
    gate hid every number this tool exists to read.
    """
    world = client.read_world_context()
    if world is None:
        return None
    controlled = world.player_controlled_character
    if controlled is None:
        return None
    return int(controlled.agent_id)


def party(client):
    """The player party as the client holds it: its id and each player's login number and state."""
    context = client.read_party_context()
    if context is None:
        return None
    info = context.player_party
    if info is None:
        return None
    return {
        "party_id": number(info.party_id),
        "players": [
            {"login_number": number(member.login_number), "state": number(member.state)}
            for member in (info.players or [])
        ],
    }


def agent_array(client):
    """The client's agent array, slot by slot: what is in each slot and, for a living agent, who it is.

    The array is `GWArray<Agent*>` (`Py4GW_Stealth/py4gw/context/agent_array.py`, `AgentArrayStruct`,
    `raw_agents`): a slot per agent id, null where no agent is. Only filled slots are listed.
    """
    context = client.agent_array.get_context()
    if context is None:
        return None
    slots = context.raw_agents
    filled = []
    for slot, agent in enumerate(slots):
        if agent is None:
            continue
        entry = {"slot": slot, "agent_id": number(agent.agent_id), "type": number(agent.type)}
        living = agent.GetAsAgentLiving()
        if living is not None:
            entry.update({
                "player_number": number(living.player_number),
                "login_number": number(living.login_number),
                "allegiance": number(living.allegiance),
                "team_id": number(living.team_id),
                "level": number(living.level),
                "hp": number(living.hp),
                "max_hp": number(living.max_hp),
                "energy": number(living.energy),
                "max_energy": number(living.max_energy),
            })
        filled.append(entry)
    return {"size": len(slots), "filled": filled}


def players(client):
    """The world context's player array: per slot, the agent it points at and its player number."""
    world = client.read_world_context()
    if world is None:
        return None
    records = world.players
    if records is None:
        return None
    return [
        {"slot": slot, "agent_id": number(record.agent_id), "player_number": number(record.player_number),
         "party_size": number(record.party_size)}
        for slot, record in enumerate(records)
        if int(record.agent_id) or int(record.player_number)
    ]


def player_agent_id(client):
    """The client's global holding the agent the player controls (`Context::GetObservingId`)."""
    value = client.read_player_agent_id()
    return None if value is None else number(value.agent_id)


def sample(client, Map, Player, Agent) -> dict:
    """Everything this tool watches, read once."""
    state: dict = {}
    state["map_id"] = guarded(lambda: number(client.read_char_context().current_map_id))
    state["instance"] = guarded(lambda: Map.GetInstanceTypeName())
    state["map_ready"] = guarded(lambda: bool(Map.IsMapReady()))
    state["player_loaded"] = guarded(lambda: bool(Player.IsPlayerLoaded()))
    agent_id = guarded(lambda: controlled_agent_id(client))
    state["agent_id"] = agent_id
    state["player_number"] = guarded(lambda: number(Player.GetPlayerNumber()))
    state["player_agent_id"] = guarded(lambda: player_agent_id(client))
    state["party"] = guarded(lambda: party(client))
    state["players"] = guarded(lambda: players(client))
    state["agent_array"] = guarded(lambda: agent_array(client))
    state["morale"] = guarded(lambda: number(Player.GetMorale()))

    if isinstance(agent_id, int) and agent_id > 0:
        def living():
            agent = Agent.GetLivingAgentByID(agent_id)
            if agent is None:
                return None
            return {
                "hp": number(agent.hp),
                "max_hp": number(agent.max_hp),
                "hp_pips": number(agent.hp_pips),
                "energy": number(agent.energy),
                "max_energy": number(agent.max_energy),
                "energy_regen": number(agent.energy_regen),
            }

        def map_agent():
            world = client.read_world_context()
            if world is None:
                return None
            records = world.map_agents
            if records is None:
                return {"array": None}
            if agent_id >= len(records):
                return {"array_size": len(records), "missing": True}
            record = records[agent_id]
            return {
                "array_size": len(records),
                "cur_health": number(record.cur_health),
                "max_health": number(record.max_health),
                "health_regen": number(record.health_regen),
                "cur_energy": number(record.cur_energy),
                "max_energy": number(record.max_energy),
                "max_energy2": number(record.max_energy2),
                "energy_regen": number(record.energy_regen),
                "effects": number(record.effects),
            }

        state["agent"] = guarded(living)
        state["map_agent"] = guarded(map_agent)
    else:
        state["agent"] = None
        state["map_agent"] = None
    return state


def array_line(found) -> str:
    """The agent array in a few words: its size and each filled slot as slot:agent/player."""
    if not isinstance(found, dict):
        return str(found)
    cells = [f"{e.get('slot')}:{e.get('agent_id')}/{e.get('player_number')}" for e in found.get("filled", [])]
    return f"size {found.get('size')} [{' '.join(cells)}]"


def summary(state: dict) -> str:
    """One console line a person can read while walking through a gate."""
    found_agent = state.get("agent")
    found_record = state.get("map_agent")
    agent: dict = found_agent if isinstance(found_agent, dict) else {}
    record: dict = found_record if isinstance(found_record, dict) else {}
    return (
        f"map {state.get('map_id')} {state.get('instance')} ready={state.get('map_ready')} "
        f"agent {state.get('agent_id')} | agent hp {agent.get('hp')}/{agent.get('max_hp')} "
        f"en {agent.get('energy')}/{agent.get('max_energy')} regen {agent.get('energy_regen')} "
        f"| map-agent hp {record.get('cur_health')}/{record.get('max_health')} "
        f"en {record.get('cur_energy')}/{record.get('max_energy')} | morale {state.get('morale')} "
        f"| party {state.get('party')} | player-agent {state.get('player_agent_id')} "
        f"| players {state.get('players')} | array {array_line(state.get('agent_array'))}"
    )


def run(args, sniffer) -> int:
    root = Path(args.py4gw_root)
    if not (root / "py4gw").is_dir():
        print(f"py4gw not found under {root}", file=sys.stderr)
        print("pass --py4gw-root, or set PY4GW_STEALTH", file=sys.stderr)
        return 3
    sys.path.insert(0, str(root))

    import py4gw  # noqa: E402
    from py4gw.agent import Agent  # noqa: E402
    from py4gw.map import Map  # noqa: E402
    from py4gw.player import Player  # noqa: E402
    from py4gw.win32 import Win32  # noqa: E402

    win32 = Win32()
    if not win32.is_elevated():
        print("this needs an elevated shell, as the sniffer does: reading another", file=sys.stderr)
        print("process's memory is refused otherwise. Start PowerShell as administrator.",
              file=sys.stderr)
        return 2

    clients = sniffer.find_clients(win32, args.pid)
    if not clients:
        print("no Guild Wars client is running (pass --pid if it is named something else)",
              file=sys.stderr)
        return 3
    for index, candidate in enumerate(clients):
        verb = "using" if index == 0 else "also running"
        print(f"--- {verb}: pid {candidate.get('pid')} {candidate.get('name') or ''} "
              f"{candidate.get('path') or '(path unreadable)'}")
    target = clients[0]
    if target.get("path") is None and target.get("pid"):
        try:
            target["path"], _ = win32._get_image_path(int(target["pid"]))
        except Exception:  # noqa: BLE001 - the path is a nicety
            pass

    out = Path(args.out) if args.out else REPO_ROOT / "recordings" / "client" / "feature" / "vitals" / (
        f"vitals-watch-{datetime.now().strftime('%Y%m%d-%H%M%S')}.jsonl"
    )
    out.parent.mkdir(parents=True, exist_ok=True)

    client = py4gw.connect(target, game_thread=False)
    started = time.time()
    last_state = None
    last_write = 0.0
    lines = 0
    with out.open("w", encoding="utf-8", newline="\n") as handle:
        handle.write(json.dumps({
            "record": "vitals-watch",
            "tool": "tools/client/vitals-watch.py",
            "started_at": datetime.now(timezone.utc).isoformat(),
            "client": {"pid": target.get("pid"), "name": target.get("name"),
                       **sniffer.exe_identity(target.get("path"))},
            "interval": args.interval,
            "note": "the client's own memory, read only: AgentLiving and the world context's MapAgent for the player's agent",
        }, separators=(",", ":")) + "\n")
        print(f"--- watching; writing {out}; Ctrl+C to stop")
        try:
            while args.seconds <= 0 or time.time() - started < args.seconds:
                now = time.time()
                state = sample(client, Map, Player, Agent)
                read_ms = round((time.time() - now) * 1000)
                if state != last_state or now - last_write >= HEARTBEAT_SECONDS:
                    record = {"t": round(now - started, 3), "read_ms": read_ms,
                              "changed": state != last_state, **state}
                    handle.write(json.dumps(record, separators=(",", ":")) + "\n")
                    handle.flush()
                    if state != last_state:
                        print(f"{record['t']:8.2f}  {summary(state)}")
                    last_state = state
                    last_write = now
                    lines += 1
                time.sleep(args.interval)
        except KeyboardInterrupt:
            pass
        finally:
            try:
                py4gw.disconnect()
            except Exception:  # noqa: BLE001 - a read-only connection has nothing to give back
                pass
    print(f"--- stopped: {lines} line(s) in {out}")
    return 0


def main(argv: list[str]) -> int:
    sniffer = load_sniffer()
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n\n")[0])
    parser.add_argument("--seconds", type=float, default=0.0, help="stop after this long; 0 runs until Ctrl+C")
    parser.add_argument("--interval", type=float, default=0.5, help="seconds between reads")
    parser.add_argument("--out", default=None, help="the JSONL file to write")
    parser.add_argument("--pid", type=int, default=None, help="the client's process id, if not found by name")
    parser.add_argument("--py4gw-root", default=os.environ.get("PY4GW_STEALTH", sniffer.DEFAULT_PY4GW_ROOT))
    args = parser.parse_args(argv)

    if sys.maxsize > 2**32:
        interpreter = sniffer._find_32_bit_interpreter()
        if interpreter is None:
            print("this tool runs under the 32-bit Python, as the sniffer does: install the 32-bit",
                  file=sys.stderr)
            print("Python 3.13 or set KRYTA_PY32 to a 32-bit python.exe.", file=sys.stderr)
            return 2
        print(f"re-executing under the 32-bit interpreter: {interpreter}")
        import subprocess
        try:
            child = subprocess.run([interpreter, str(Path(__file__).resolve()), *argv])
        except KeyboardInterrupt:
            return 130
        return child.returncode
    return run(args, sniffer)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
