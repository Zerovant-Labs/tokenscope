// Interactive example on the saved synthetic pilot report. No network, no upload, no scan: it only reads the embedded JSON.
(function () {
  "use strict";
  var el = function (id) { return document.getElementById(id); };
  var data = JSON.parse(el("pilot-data").textContent);
  var report = data.report.report, scan = data.scan, scope = data.scope;
  function text(tag, s, cls) { var n = document.createElement(tag); n.textContent = s; if (cls) n.className = cls; return n; }
  function pointer(doc, ptr) {
    if (ptr === "") return doc;
    var cur = doc;
    ptr.split("/").slice(1).forEach(function (raw) {
      var k = raw.replace(/~1/g, "/").replace(/~0/g, "~");
      if (cur === undefined || cur === null || typeof cur !== "object" || !(k in cur)) { cur = undefined; return; }
      cur = cur[k];
    });
    return cur;
  }
  function renderItems() {
    var show = {}; ["assessed", "inconclusive", "unassessed"].forEach(function (d) { show[d] = el("f-" + d).checked; });
    var body = el("items-body"); body.textContent = "";
    var n = 0;
    report.items.forEach(function (it) {
      if (!show[it.disposition]) return;
      n++;
      var tr = document.createElement("tr");
      tr.appendChild(text("td", it.kind)); tr.appendChild(text("td", it.name));
      var td = document.createElement("td"); td.appendChild(text("span", it.disposition === "unassessed" ? "UNASSESSED" : it.disposition, "badge " + it.disposition)); tr.appendChild(td);
      tr.appendChild(text("td", it.detail)); body.appendChild(tr);
    });
    el("items-count").textContent = n + " of " + report.items.length + " items shown";
  }
  function renderFindings() {
    var box = el("findings-box"); box.textContent = "";
    if (!report.findings.length) { box.appendChild(text("p", "No findings in this report. That does not mean the program is safe.")); return; }
    report.findings.forEach(function (f, i) {
      var c = document.createElement("div"); c.className = "card";
      c.appendChild(text("h3", f.title));
      c.appendChild(text("p", f.rule_id + " · " + f.severity + " · instruction " + f.instruction));
      c.appendChild(text("p", f.message));
      var b = text("button", "Show the evidence this points to"); b.type = "button";
      var out = document.createElement("pre"); out.hidden = true; out.id = "ev-" + i; b.setAttribute("aria-controls", out.id); b.setAttribute("aria-expanded", "false");
      b.addEventListener("click", function () {
        var open = out.hidden; out.hidden = !open; b.setAttribute("aria-expanded", String(open));
        if (open) { var v = pointer(scan, f.evidence); out.textContent = "pointer " + f.evidence + " into the saved scan\n\n" + (v === undefined ? "(not present in the saved scan)" : JSON.stringify(v, null, 2)); }
      });
      c.appendChild(b); c.appendChild(out); box.appendChild(c);
    });
  }
  var explain = {
    no_prior_assessment: "No earlier pinned digest was given, so there is nothing to compare. This is a first assessment.",
    digest_unchanged: "The observed bytecode digest equals the earlier pinned digest. The program bytes are the same. The tool does not say whether anything was fixed.",
    digest_changed: "The observed bytecode digest differs from the earlier pinned digest. The program bytes changed, so earlier results do not carry over and a retest is a new assessment."
  };
  function renderRetest() {
    var prior = el("prior").value.trim().toLowerCase(), obs = report.observed_program_sha256, state;
    state = prior === "" ? "no_prior_assessment" : (prior === obs ? "digest_unchanged" : "digest_changed");
    el("retest-state").textContent = state; el("retest-text").textContent = explain[state];
  }
  ["assessed", "inconclusive", "unassessed"].forEach(function (d) { el("f-" + d).addEventListener("change", renderItems); });
  el("prior").value = scope.prior_program_sha256 || "";
  el("prior").addEventListener("input", renderRetest);
  el("use-observed").addEventListener("click", function () { el("prior").value = report.observed_program_sha256 || ""; renderRetest(); });
  el("clear-prior").addEventListener("click", function () { el("prior").value = ""; renderRetest(); });
  el("observed").textContent = report.observed_program_sha256 || "(none)";
  renderItems(); renderFindings(); renderRetest();
  el("demo-live").hidden = false; var s = el("demo-static"); if (s) s.hidden = true;
})();
