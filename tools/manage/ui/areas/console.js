/* Console: command lines run on the running world, as its own console would run them. */
(function () {
  "use strict";
  var h = Kryta.h, ui = Kryta.ui, api = Kryta.api;

  Kryta.area({
    id: "console",
    label: "Console",
    group: "Server",
    hint: "command lines run on the running world",
    render: async function (view) {
      var data = await api.get("/console/commands");
      var result = h("div", null, ui.empty("No command run yet", "Type a command line and run it; the world's answer appears here."));
      var formHolder = h("div");
      var commands = data.commands;

      function show(title, text, bad) {
        Kryta.clear(result);
        result.appendChild(ui.check(ui.badge(bad ? "error" : "answered", bad ? "bad" : "ok", true), title));
        result.appendChild(ui.log(text || "(an empty result)"));
      }

      function run(command) {
        return api.post("/console/run", { command: command }).then(function (answer) {
          show(answer.command, answer.result, false);
          ui.toast(answer.command + " answered.");
        }, function (error) {
          show(command, error.message, true);
          throw error;
        });
      }

      function drawForm(line) {
        Kryta.clear(formHolder).appendChild(ui.form({
          fields: [{
            name: "command", label: "Command line", full: true, value: line, placeholder: "server info",
            hint: "As typed at the world's console. \"help <command>\" shows a command's own help."
          }],
          submit: "Run",
          onSubmit: function (values) { return run(values.command || ""); }
        }));
      }

      drawForm("");
      view.body(
        data.available ? null : ui.banner("The running world did not answer, so its list of commands is not available: " + data.error),
        ui.grid("g2",
          ui.card("Run a command", formHolder),
          ui.card("Result", result)),
        h("br"),
        ui.card(["Commands", h("span", { class: "muted", text: commands.length + " from the world's commands" })], ui.table({
          columns: [
            { label: "Command", sort: function (row) { return row.name; }, value: function (row) { return h("code", { text: row.name }); } },
            { label: "Sub-commands", value: function (row) { return row.sub_commands ? "yes - see its help" : h("span", { class: "muted", text: "none" }); } }
          ],
          rows: commands,
          onRow: function (row) { run("help " + row.name).catch(function () {}); window.scrollTo(0, 0); },
          empty: { title: "The world is not answering", text: "Start it from Services, or check ControlPort and ControlCredentialFile in manage.json." }
        }), { flush: true }));
    }
  });
})();
