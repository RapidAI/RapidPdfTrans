# Changelog

## Unreleased

- A radical or subscript that already overlaps its base is not treated as a seated-hole collision, so a clean inline-math sentence stays translated. A restored minus power uses a hyphen the text face can draw. A formula echo before its hole is dropped, and a loose `−9` is seated on that `10`. A right-column algorithm line number is not joined onto the left-column sentence beside the gutter.
- Apple Silicon SDK and wheel jobs run on `macos-15`. GitHub retired the `macos-14` runner, so those jobs never started.
- SDK packaging and the CI shared-library smoke find the cdylib in Cargo's current build output. Cargo no longer writes that library to `release/deps`.
- The Go binding links `librapidpdftrans.a` by path, so `go test` accepts the flag on toolchains that reject `-l:`.
- A dense-math paragraph stays in the source only when its seated holes collide or the Chinese still contains an English clause. Reordered holes and identifiers such as `ImportError` stay translated, and a fallback keeps every glyph of that paragraph on its source line.
- A surd that overlaps its radicand stays in the formula hole, a dropped `10^{-9}` returns to its base, and a section letter that shares the heading's text operator no longer leaves the heading in English.
- Kept ink inside a ruled table stays on its baseline, including a dimension cell kept as unchanged or formula. Affiliation marks follow the redrawn author name, and a semicolon-delimited input line keeps its hanging wrap.
- A stacked dimension cell stays one bracketed block, a column push ignores a paragraph whose source box runs through the table, and comma-separated affiliation marks stay on the author they follow.
- A one-line table cell is not pushed by the column chain, so `US` and `DBN` stay on their row. A title-case line that opens a paragraph is translated as one line, a display wrap such as `Ktype of B` stays in the formula, and the clause after a kept formula stays on that baseline.
- A numeric results row, and a remarks cell whose neighbor sits on its left, stay inside the ruled table, so the label columns are not rewritten across the rules. A numbered heading stays its own segment and is translated.
- A kept table cell is not moved as a display formula, a long reference still keeps its remark inside the ruled table, stacked remarks stay on their own rows, and a translated cell redraws the source cells that share its text operator.
- Newtx inline formulas keep their digits and relations in one hole, a body paragraph or section heading between two ruled tables stays prose, and a display line with a short roman label is not translated.
- A text-face exponent such as `−51/40` stays in its sentence, and a shortened paragraph is not pulled up onto a kept run-in label on the next paragraph's first baseline.
- A paragraph that was pushed down also pushes the next block in its column, text-face exponents on a short formula line stay in that sentence, and a saved translation is reholed from its glyphs when the hole count changes.
- A formula wrap that still carries the sentence stays in that paragraph, a display sum under the sentence stays with the equation, and a replayed translation keeps its Chinese when the saved holes only changed spelling.
- LLM settings fall back to `OPENAI_API_KEY`, `OPENAI_BASE_URL`, and `OPENAI_MODEL` when no `RPT_LLM_*` variable is set. Flags win, then `RPT_LLM_*`; the groups are never mixed, and a missing `OPENAI_BASE_URL` or `OPENAI_MODEL` is an error naming the variable.
- `skills/rapidpdftrans/SKILL.md` is an agent skill for `rpt translate`; `skills/install.sh` installs it in one command (see README).
- A translated line that runs into a kept math atom on its baseline is narrowed by up to a fifth to end in front of it, instead of falling back to English.
- A shared baseline splits at the gutter when the left column is about 18em wide (span 22em), so the tail of a right-column paragraph is not read into the left column's last line.
- Two blocks side by side in different columns are no longer merged into one stacked paragraph, so a left-column bullet and the right-column paragraph beside it stay separate segments.
- A number with more ink after it on its row (a table cell) is no longer seated as an inline page number, so the cell's digits are no longer stacked.
- Retry a reply that only changed punctuation and kept four or more source words in a row (a half-translated heading).
- A paragraph that runs from the bottom of the left column to the top of the right one is sent in reading order (left column first).
- A display formula is not lifted over kept source text, such as an algorithm's `Input : Seed dataset` line.

- A formula cut across a reflowed line break is placed once, and a script that sits right after placed ink is no longer snapped onto an earlier hole (`2BK次` stays whole).
- Scripts seat on non-ASCII letter bases such as π, which is then drawn from the source glyph (math italic).
- A one-line algorithm step (`8 return π*`) keeps its small step number; raised footnote and affiliation marks are not treated as step numbers.

- A translated line drawn over a paragraph kept in English now falls back too,
  so a fallback paragraph is never overprinted.
- Formula fragments split off by the other column's lines rejoin their line;
  bar, tilde and dot accents sit on their base letter; a later formula on the
  same line clears an earlier one's ink (`p̄_t = 1/|R_t| Σ p_j`).
- A math letter whose scripts are one placeholder stays in the words, so
  `return π*_θ` keeps the scripts after the letter.

- Layout is now deterministic: internal hash maps use a fixed hasher, so the
  same input and replay give the same pages on every run.
- Rewrite is much faster on long papers (97-page paper: 896s to about 175s;
  2504.15476: 56s to 16s on replay), with pixel-identical output.
- Peak memory during rewrite drops by about 23% (97-page paper: 1091MiB to
  841MiB). Glyph dispositions share one copy of the segment translation.
- A gateway that answers every call with the same client error (4xx) is
  treated as down. The Google backend no longer retries refusals.
- A semicolon list of titles (film or paper names) left in English is counted
  as names, not as an untranslated body paragraph.
- Big delimiters, scripts and sum limits touching a moved display formula move
  with it as whole segments. Prose from the other column is no longer joined
  into a display line.
- A roman-digit script such as the `(1)` of `i^{(1)}` stays on its math
  letter instead of becoming its own segment, and set braces in the symbol face
  around a hole join it as a pair (`R_0 = {i^{(1)}}`, `{r_i}` no longer lose a
  brace).
- The math-overlap check looks at a moved formula glyph where it was moved
  to, and no longer counts erased glyphs as painted. On the six held-out
  papers its notes drop from 46 to 2. Translated text that runs 3pt or more
  into math left at its source place now sends that paragraph to the
  overlap fallback (the source is kept), like other region failures.
- A lone `}` closes the hole after the one that took its `{`
  (`R_t ∪ {i^{(t)}}`, `F(x, {W_i})`).

## 0.1.8 — 2026-10-29

Tag `v0.1.8`. This changelog is the release note.

- New document-level limits for flaky gateways. `--max-translate-secs N` (or `RPT_MAX_TRANSLATE_SECS`) caps the wall time of all model calls; after it no request is sent, the remaining paragraphs keep the source and `rpt` exits 2. A refusal a retry cannot fix (`401`, `402`, `403`, `404`, `410`, or a `400`/`429` whose body says access denied, overdue, quota, invalid key) is no longer retried, and after `--gateway-down-after N` (default 6, `RPT_GATEWAY_DOWN_AFTER`) consecutive refusals the job stops sending and finishes with the source kept (bad key on 4 pages: 4 s, 7 calls, exit 2). `409` is now retried like `502`.
- `rpt translate` always ends with one stderr line, even with `--progress off`: `rpt: summary elapsed=… segments=… kept_source=… calls=… peak_rss=…MiB` (peak RSS is `VmHWM`).
- A segment that reaches the report without a translation keeps its source with a diagnostic instead of failing the job (`segment N was not translated`); this was the last path that could still abandon a PDF after the `no translation for segment N` fix.

- An unchanged formula fragment made only of single letters and operator names (`exp ⟦0⟧ K⟦1⟧ exp ⟦2⟧`) stays formula ink, and an unmapped `∑` moves with its display formula, so the fraction no longer splits from its sum.

- Reflow keeps a formula that opens a line and one that starts just inside the gap between slices, reserving the width the formula paints, so `{g_1, …, g_20}（框 2）` no longer draws text over the set.

- A kept reference line ending at the column gutter no longer joins the display formula that starts the next column, so the reference stays put and the layout check stops reporting a split there. Big display parens join the formula they wrap, and a tall fraction keeps its denominator.

- A kept formula lead (`p_ij =`) now moves with the display formula beside it instead of staying behind when the formula is shifted.

- The layout check reports `math overlap` when a translated character is drawn over a math glyph still painted in the source (`(si,k, Gi,k)被添加`). It is a note, not a failure, while its false-positive rate is measured.
- A display formula's big CMEX delimiters no longer join the prose heading above them (`Defini(tion 3 (Fisher Infor)mation`), and a lone delimiter line no longer acts as a column margin that splits a hanging bullet.
- Formula marks (`⊤`, `−1`) sitting most of an em below a prose line are no longer glued into its words (`Info⊤r)m−a1tion`).
- Dotted section headings that wrap with a hanging indent are joined back into one heading.
- Italic bullet items with a bolder lead stay whole; a bold lead over a roman body still splits.
- A styled run-in stays with its paragraph when the paragraph continues into the next column (prompt boxes).
- The display-glyph audit accepts translated lines that keep their math text in order (formula paragraphs).
- The in-line gap audit ignores neighbours past the line's own source extent (gutters, boxes in the next column).
- A Greek base letter that ends a slice in front of its seated sub/superscript (`和 σ` + `²path`) seats the formula after the letter instead of pushing the letter over the next slice.
- A bold run-in label no longer takes a paragraph in the next column on the same baseline as its body (it was redrawn in the label's column).
- A line that ends in a hyphen break no longer takes the next column's last words on the same baseline (`conversa-` … `data.`), which made the paragraph overflow.

### Fixed

- Metric names with `@` (`Recall@k`, `NDCG@10`) are no longer taken for e-mail addresses. They made a body line look like an author column, so the English source was redrawn over the Chinese and the overlap fallback reverted whole paragraphs (arXiv 2504.15476: 2183 → 809 English-body glyphs; pages 5, 6, 7 clean).
- A paragraph still untranslated after every retry is no longer silent: `rpt` prints `warning: N paragraph(s) left untranslated after retries`, adds it to `layout_warnings`, and exits with status 2 (the PDF is still written). Diagnostics of paragraphs the leftover rounds recovered are dropped.
- When the second pass splits a failed batch, the half that translated is kept; only the refused paragraphs stay source. Gateway error bodies are now in the message (`LLM HTTP status 400: …`).
- The body line just above a table (`all test conversations.`) is released from the table when it continues the paragraph above in the same face and size.
- A dotted section heading joins its hanging wrap (`2.4 Pipeline: From … CRS` / `Training Data`).

## 0.1.7 — 2026-10-28

Tag `v0.1.7`. This changelog is the release note.

### Fixed

- Intentional formula keeps are not overwritten by `gloss_echoed_words` or `settle_translation` (so `(high)` stays Latin instead of becoming `处理`).

- Short formula annotations (`(high)`, `from εeval`, `trajectory randomness`) stay glyph-identical so CJK width does not paint them through the body line under a display equation.

- A paragraph in the right column is no longer pulled up onto the paragraph above it by a small math label in the left column (`(low)`); the vacant-gap hole closer now needs both blocks in one column. Fixes the GuideEvolve p4 throwback paragraphs that fell back to English.
- Debug switches `RPT_DEBUG_OVERLAP`, `RPT_DEBUG_NO_FALLBACK` and `RPT_HOLE_DEBUG` print overlap pairs, skip the overlap fallback, and trace the column hole closer.
- A figure's invisible text layer on a born-digital page is no longer painted in Chinese over the figure's English pixels (guide p10 overlap and tofu).
- A justified column paragraph with an indented first line and short last line is no longer centered.
- An APA author line split from its title (`Shen, X., … (2024).`) is kept as a reference.
- Linux Libertine `TB`/`TI`/`TBI` faces are read as bold/italic, so bold run-in headings keep their weight.
- A display equation that moves up with its shortened paragraph no longer leaves ghost `′ ˆ` shards and its fraction bar at the old position; wide fraction bars inside a display line move with it.
- An `Appendix A.2.2 …` heading run into its first sentence now ends the bibliography instead of being kept as a reference entry.
- A gateway HTTP 400 or 504 is retried like a 5xx; the pooled gateway returns 400 for transient upstream failures.
- A widely justified narrow-column line (`All   three   attacks …`) stays one segment instead of splitting into word cells.
- Subscript words a few points under the line (`σ²_ctx … σ²_proc`) join that line instead of forming a baseline that stacked two Chinese lines (guide p4 overlap fallback).
- A `”` drawn as its own slice before `。` goes up with the period; the words start at the quote's place.
- URLs, file names, reference author runs, letter-spaced code and math alphanumerics are kept as-is and no longer retried; coverage counts them as intentional (`url`).
- Coverage records the page of each leftover English body (`english_body_pages`).
- Column stitching checks a snapshot of column heads, so a paragraph ending in a colon no longer jumps into the middle of the next column (guide paper p4 mega-segment hid 2600 English glyphs as math).
- A math stack no longer chains a brace label or the next indented paragraph.
- A line opening on `”。` carries both closers to the line above, not just the quote.
- A full-width CJK bullet is moved left so it no longer overlaps the list text.
- Retry rounds are logged (`rpt: retry round N: X still English, Y fixed, left: ids`) with progress on or `RPT_RETRY_LOG=1`; the log also names request failures, unparsable replies and lost placeholders.
- A reply cut short because the reasoning model spent its token cap thinking is retried once with four times the cap instead of being treated as a failure (29747 title stayed English).
- Each gateway call inside a retry budget gets a longer timeout (half the budget, at least the base), and the failed-batch pass uses the first leftover-round budget.
- Accented Latin names (`Gaëtan`) count as names, and a postal address (`Am Fasanengarten 5, 76131 Karlsruhe, Germany`) or a short comma list is no longer counted as an English body paragraph (29747 p1: 173 → 0).
- The in-line gap check skips a neighbour that belongs to the next column; narrow two-column pages reported the gutter as a gap (29747: 116 → 5 warnings).
- A segment made only of split-off primes and accents (`′ ˆ`) stays with its formula instead of being redrawn or blanked (RRSI eq. 6 `Ĉ(H′)`).
- A run-in label with inline math (`Ridge/𝐿2-Style …`) keeps its subscript in place instead of moving it after the full stop.
- A wrap that opens with the symbol the sentence names (`… the current harness` / `𝐻𝑡, let`) stays in the sentence (RRSI p6).
- A line that opens after a seated formula (`最后，(𝛽0, 𝛽1) 编码…`) is no longer pulled to the paragraph edge over that formula, which also left a wide gap later in the line (RRSI p22 34.5pt).
- A formula hole follows its line when column holes close even if a blank slice between holes stayed behind; `ℬ_b`, `𝒟_b` and `d_i : i ∈ ℬ_b` were painted off the page area (SpatialBrain p5).
- Segments still in English after the batch passes get up to three retry rounds with growing backoff and budget: solo, then the stricter fallback prompt, then solo, fallback and sentence by sentence. Echoed replies are never accepted.
- A bold run-in label (`Ablation Analysis.`) stays on its paragraph's baseline instead of being pulled up alone when column holes close.
- When a run-in label's paragraph continues on the next page, its first line now starts one space after the translated label instead of leaving a wide gap.
- An author line with affiliation digits whose last author wraps (`…, Chengsong Huang4, Han`) is kept as names instead of counted as an English body paragraph (RRSI p1).
- A signed or fractional number written with math-font operators (`−6/`, `= −1.377`) is one inline hole: prose digits between or right after the operators join the placeholder instead of leaking into the sentence (SpatialBrain p14).
- A formula seated at a hole that reflow trimmed to the end of a slice lands one space after the last character, and a standing glyph left of the seat no longer counts as formula tail ink, which pushed `的` past `−6/` (SpatialBrain p14).
- A numbered list item is always left-aligned on its hanging indent; two source lines that happened to look centered drew the words over the number (SpatialBrain p21 `3.`).
- A slice after an inline formula is measured against the source paragraph's right edge, so a two-line paragraph no longer parks `= 1。那些可采纳` at the start of the next line under the next formula (RRSI p20).
- A formula's tail no longer chains through italic letters or the sentence's own commas, which pushed the translated `、` of `w_s、w_c、w_n` past the last formula (RRSI p22).
- A booktabs table of words (three or more equal rules, cells two em apart) is kept glyph-identical even without numbers; wrapped caption lines are left out (SpatialBrain p14 Table A1).
- Primes and spacing accents (`H′`, the `ˆ` of `Ŝ`) attach to their host line instead of becoming their own segment, which drew them over the translation (RRSI p22).
- An inline formula is no longer pulled left over a preceding formula when tightening the gap after an atom like `max` (RRSI p22 `max(S★, Ŝ(H_{t+1}))`).
- An equation tag wrapped between two listing lines stays with the listing (RRSI p20 `(12)`).
- A line never wraps between an inline hole and its relation and short value (`a_i = 1`).
- `RPT_REPLAY_LENIENT=1` keeps the source of segments missing from a replay file and lists them.
- A full-size `+`/`−` before an inline hole is no longer taken for a stray formula script, so a sentence like `Here w_s,w_c,w_n ≥ 0 … −w_cΔC` is translated instead of kept English (RRSI p22).
- English leftovers get a second retry round: a gateway that stalls on connect failed a batch and its solo retries, which kept whole paragraphs English and made leftover English swing run to run.
- An inline hole that opens a bracket (`g_t(`, `ν_t(`) takes its closer and any inner hole (`𝐻′`) on the same baseline. Every caller of the hole builder sees the same holes, so the unholed-math check no longer keeps a sentence in English over a stray `)` (RRSI p20 `Here 𝒯_t … g_t(ℓ)`).
- A paragraph that opens with a bold or italic run-in heading (`Baselines. Qwen3.5-2B …`) is no longer stitched onto the sentence above it as a continuation; the heading splits from its body again.
- A text-only ruled table wider than its caption keeps every cell: short lines between the table's horizontal rules stay with the table, and a bold header row is no longer released as a group label (29747 Table 3 edge columns and header were translated).
- QA pass after layout: a drawn line flagged for a translated figure label or a rewritten display equation falls back to its source glyphs in the next layout round, like an overlap.
- Unchanged contents rows (`B Baseline Methods ……… 18`, `A.1 Terminal-Bench 2.1`) keep their source glyphs: they are no longer redrawn as a body line or chained as a wrapped prompt, which dropped or added bold and pulled the page number to the title.
- An overflow check measured the column from the first slice of each margin line, so a paragraph split around inline math looked narrow and its in-column slices were parked on the next baseline over other text.
- The tail after `⟦0⟧ = ⟦1⟧` is no longer pulled back over the second formula when closing the gap after the first.

- A paragraph that continues on the next page starts beside its bold run-in heading (`Harness evolution.`) instead of under it, and an overlap between a short label and a long paragraph now keeps only the label in English, not the whole paragraph.
- An echoed English paragraph whose `and`/`if` were glossed as 且/如果 is sent to the model again instead of being painted as mixed English.
- Long articles rewrite much faster: glyph lookups by id, reference mates and several layout passes no longer rescan every glyph in the document (the 1702.05747 Elsevier replay spent over 18 minutes in coverage marking and figure-label audits; the whole replay now finishes in under 2 minutes instead of about 19).
- A closing bracket, quote, colon, or `！`/`？` that wraps to the start of a Chinese line hangs on the line above, like `。` and `，` already did.
- Affiliation lines led by a raised marker (`ᵃChair …`, `ᵇKASTEL …`) stay separate paragraphs, so their longer translations no longer run into each other.
- A sentence that continues after a superscript hole (`{0,1}^{|E_t|}, with z = 1 when edit j`) stays one line instead of lending its superscript to the line above.
- Email contact lists (`Email addresses: a@x.de (A. Name), …`) stay original instead of being reflowed into each other.
- Spaced contents leaders (`A.1 Terminal-Bench . . . . .`) stay original even when the page number sits on its own line; only the title is translated.

- An algorithm block (`Require:`/`Data:` and its numbered steps, `algorithmic` or algorithm2e style) stays original; only its `Algorithm 1 …` caption is translated. `RPT_ALG_DEBUG` prints the kept lines.

- A table's own notes (`ᵃ Visible if …`, `† …`) stay original with the grid. The paragraph interrupted by the table now continues past the notes instead of ending at them.

- Table column headers stay glyph for glyph with the rest of the grid. A translated header row no longer misaligns with its cells.

- A footnote at the foot of one column no longer continues into the next column's body when the type size differs; the email footnote used to swallow the first paragraph of the right column.

- Only a theorem-style label (定义, 例, 证明 …) snaps to the formula on its baseline. A wrapped line that merely starts with 证 or 例 (`证器将其评分记为`, `例如`) used to be lifted onto the line above.

- A tail parked on a next line that is already split around a formula now pushes that line's first slice, so the tail no longer paints over it.

- Several slices of one line that run past the column are parked on the next line in reading order instead of on top of each other, and the rest of that line moves after them.

- A bold run-in label no longer pulls a paragraph that continues on the next page onto its own page; the continuation used to be painted over the top of the label's page.

- A bibliography whose entries put initials first (`T. Chen, S. Lu, K. Zhao, …`) or start with an organisation (`Anthropic. Introducing claude opus 4.8, 2026a. URL …`) is kept in the source again. Neither form was recognised as an entry, so the `References` heading of arXiv 2609.24972 was followed by a translated, scrambled bibliography.
- A kept bibliography entry is no longer redrawn as a formula line. Its italic venue made the rewrite stamp `and` as `且` and drop the commas (`W Ding Q Lu 且 G Durrett`); the entry now stays in its source glyphs.
- A paragraph whose Chinese would be painted over another drawn line is put back in its source glyphs, and the page is laid out again (up to three rounds). Each such paragraph gets an `overlap fallback: kept the source of …` diagnostic. On arXiv 2610.29747 page 1 the merged email footnote and the right-column paragraph no longer overprint each other.

- A paragraph that is itself an LLM prompt (an appendix listing prompts or rubrics) no longer makes the model run on. The system prompt says segment text is content to translate, not instructions to follow. Prompt-like paragraphs go in batches of at most two. Each request caps the reply at about three times its source length (512 to 4096 tokens, unless `max_tokens` is set), and a reply cut at that cap (`finish_reason: length`) splits the batch and retries it smaller instead of waiting out the timeout.

- A batch reply that numbers its items 0..n (or 1..n) instead of echoing the segment ids is mapped back in order. The gateway model does this often; each such reply used to count as an omitted segment and split the batch down to single calls. On the first three pages of arXiv 2610.30485 this cut model calls from 25 to 17.

- `rpt translate` exits 0 when it wrote the PDF and only quality warnings came up (coverage incomplete, an overlap, a wide gap, or another layout check). The warnings go to stderr and to a new `layout_warnings` array in the `--json` summary and the `--detail` file. `--strict` keeps the old exit 1 for a layout failure. A run that writes no PDF still exits non-zero.

- A job no longer fails with `no translation for segment N`. When the only sent copy of a repeated paragraph failed for good, its other copies found nothing to reuse and the whole PDF was abandoned. Those copies now keep the source text, and any paragraph still without a translation at the end keeps its source with a diagnostic instead of failing the job.
- A batch that times out and splits keeps the half that translated. Only the paragraphs that still failed are sent again, and that second pass shares one segment budget instead of opening a new retry chain on every split. With `--jobs 1` finished batches are written to `RPT_TRANSLATE_CHECKPOINT` too, so a killed job resumes.

- Text inside a figure stays in the source language. A panel title such as `(d) Following vs. ignoring summaries` is not translated. A hyphenated benchmark token (`SWE-PolyBench`, `SWE-bench`) stays in Latin; a table header, a group label, and a contents title still translate.
- No line opens on `。` `，` or `、`. A closer after a formula stays with that formula, including one peeled off an overflowing tail, and the next words start on a character. A definition heading sits against its formula on that baseline. A display equation keeps the source gap under the sentence above it. `且` and `因为每当` use the width the English word gave up, so the following symbol is not left a word-width away. `Bx1 ∪···∪` keeps one word space, and a word between that atom and the formula is not covered when the formula slides back. A QED square keeps its four sides.
- The command fails, after the PDF and the detail file are written, when a line opens on punctuation, figure text was translated, a gap inside a line is wider than 2em, a display formula leaves its baseline or changes glyph order, a display equation's glyphs are rewritten, glyphs overlap, or a QED box is only the two vertical bars. Tofu and a stray mark stay warnings.
- A display equation is never rewritten. newtx math (`NewTXMI`, `txmia`, `txsy`, `txex`) counts as a math face, so the formula stays in the source glyphs instead of being flattened into the paragraph. Inline math that cannot be held as a hole keeps that sentence's original line. A wrapped prose word such as `empty` is not a display. A display on its own baseline still lifts toward the sentence above it; the example under it is not dragged, because the atoms seated on that line would split. An example label stays on the sentence it introduces, so the next example is not drawn on the previous label. Overlapping runs fail the command; the sidebearing between two letters of one word does not.
- A display equation such as `A × B = {⟨x,y⟩ : x ∈ A and y ∈ B}` moves as one line, including the letters and `且` on either side of the math. `令`, `因为`, and `每当` use the regular face unless the source word is bold. The word after `∪···∪` keeps one space. A comma after a bare formula (`，依此类推`) sits on that formula, and a subscript already written in the sentence is not drawn again at the old English x.
- A bold or italic run-in heading stays bold (or italic) in the translation and is set on the same line as the sentence that follows. LaTeX medium (`NimbusRom-Medi`) is that bold face. A medium running header is not enlarged.
- A table column header is translated with the caption. Numeric cells stay in the source language.
- A formula hole reserves the width of the ink that was seated in it, including neighbors absorbed after the hole was measured, so the following text does not land on the formula. A formula that reflow left on the next word is moved back onto that hole. Set elements the translation echoes (`a`, `b`, `}`) stay in the hole. A brace tail the echo did not consume is still dropped. Letters of the sentence on that baseline are not treated as part of the formula, so the translation is not pushed onto the words that follow the hole.
- Angle brackets in an ordered pair are part of the formula, so a definition and a Let/Since line are translated instead of left as a scan misread.
- A wrap that starts in the middle of a word stays on the paragraph edge. A closing `。` after a formula hole stays with the last ideographs.
- A formula that cuts through an atom such as `Bx1` moves past the whole atom, and a subscript left below its base is raised back under the letter.
- A table column header the model echoed in English is sent again, including an echo that only deleted the spaces. Title-case headers (`Trigger Optimization Context`) are not treated as an author byline. A one-word section title, an acronym, and a personal name are not retried.
- An ordered pair whose letters are in the text face stays in one formula hole, so `x,y⟩,z⟩` is not wrapped onto the next line.
- A body sentence that contains formulas is translated, including a definition line (`and`) and a Let/Since line. A pure equation stays in the source. When the model copies the definition and only changes the stop, `and` is still written as `且` in place of that word.
- A transpose tack (`⊤`) and a precedes sign (`≺`) in a prose sentence use an ASCII stand-in the CJK face can draw. One missing mark no longer leaves the paragraph in English. A variation selector is dropped the same way as a zero-width space. An unmapped math symbol is dropped rather than keeping the paragraph in English. A formula hole (`⟦N⟧`) is not one of those symbols.
- A prose paragraph is drawn when the translation names the formula holes it still contains. Extra formula runs that were never a hole do not pin the paragraph in English.
- One segment's connect and retry budget is about two request timeouts, so a stuck segment cannot keep retrying for many minutes. A batch that times out shares that budget with its splits and the echo pass, instead of starting a new two-timeout chain on every half.
- A line that starts after a formula on the same baseline keeps that x. The translation is not pulled left onto the formula.
- A period that shares its text operator with a translated word (`∅. But if`) is drawn again, and the English word is blanked.
- A short leftover English clause (`But if`) is removed from a Chinese sentence. Same-baseline formula ink that covers translated text is reported as an overlap.
- Blanking a word inside a formula (`and` → `且`) keeps that operator's cursor advance, so the following glyph stays on its source x instead of sliding onto the replacement.
- `Definition 1.24` stays one heading (`定义 1.24（笛卡尔积）`). A numbered definition that shares its line with a formula is drawn in Chinese and the formula stays in the source glyphs.
- A column gap that was already empty (a running header, a caption above its grid) is not pulled closed. A gap is closed only when a drawn line absorbed the ink that used to fill it.
- An English word is not broken at a capital (`SelfCompact`, `FewShotPromptTemplate`).
- Title-case column headers with a wide word gap (`Trigger`, `Optimization`, `Context`) are separate segments. A medium group label under the caption (`Full-history baseline`) is translated; a method cell on a numbered row stays in the source language.
- A line that opens on `。` or `，` moves that mark onto the previous line of the same paragraph.
- Drawn text is checked for a same-baseline overlap, a tofu box, and a stray one-character line. The notes are diagnostics.
- `定义 1.24` is not rewritten as `定义：1.24`. A definition heading that shares its baseline with `⟨a,b⟩` is stamped in Chinese; the italic variables are not treated as a following sentence. A formula line whose Chinese is only `令` / `因为每当` keeps the source operators. `{x1, …, xn}` braces the segmenter dropped are put back. `Bx1` is not an author mark. A flush paragraph is not given a first-line indent, and a second subscript moves with its formula row. `⟨x,y⟩∈` is one hole: the letters in front of `⟦N⟧` are seated with the closing bracket, and that stub is not drawn again. An angle-bracket formula is not broken at a comma. A subscript that reflow left under a later word is put back on its letter. A `。` is not pulled onto a line that still ends inside a formula. A hyphenated line that starts after a heading is not treated as a second column, so the sentence stays in reading order. A formula that covers the words in front of its hole (`形如`) moves past those words instead of pushing them behind the formula. A list index (`x1,`) stays on the baseline. An indented continuation returns to the paragraph edge even when the line above ends on punctuation. A wider run-in (`证明。`) keeps the seated formula between `形如` and `的元素`. A wrapped `。` joins the right-hand slice of the line above, and a tail that runs past the column drops onto the next line.

## 0.1.6 — 2026-10-23

Tag `v0.1.6`. This changelog is the release note.

### Requests

- `--timeout-secs` is a hard deadline for the whole call: DNS, TCP, the TLS handshake, response headers, and the body. A server that accepts and then stays silent, or that trickles the body, is cut off and retried. The same budgets apply to Google and to the CJK font download.
- Progress names the phase (`connect`, `recv-body`, `retry`) and the segment in flight. A batch that is still running when the deadline passes prints `watchdog: aborting segment … page … stuck in …`.

### Coverage

- A reply that is mostly Chinese but still contains a source sentence (at least six words and 40 letters) is sent again. If that sentence is still there, those glyphs are `english-body` and the document is incomplete.
- Blanking a text operator no longer deletes a Latin sibling that was not redrawn. If the face cannot draw that sibling, the operator stays and the paragraph is `untranslated`.
- Bilingual output clones form XObjects before rewrite, so text that lives in a form remains on the source pane after the form is edited.

## 0.1.5 — 2026-10-22

Tag `v0.1.5`. This changelog is the release note.

### Requests

- Each LLM and Google call has a deadline of 60 seconds (`--timeout-secs`, JSON `timeout_secs`). A stalled socket is abandoned and retried with backoff, up to four attempts. A hung connection cannot hold the job open.

### Progress

- `rpt translate` writes progress to stderr: pages and segments done, segments per second, calls, and retries. A line that starts `waiting Ns` means no segment finished in that time. The rewrite phase prints `rewriting` and a line every five seconds, then `wrote` the output path. `--progress json` prints one JSON object per update. `--progress off` is quiet. The library default stays quiet.

### Memory and output

- Stdout JSON is a summary (page info, glyph count, coverage counts, translations, translator stats). `--glyphs` prints the per-glyph document on stdout. `--detail FILE` writes that document to a file.
- Bilingual output reuses the source image and font objects instead of cloning the PDF. Unreferenced page objects are dropped after the pages are composed.
- Coverage counts references, figures, tables, code, math, and names as intentional keeps. Only a real miss (an untranslated body paragraph, overflow, a missing glyph, a missing font, or an incomplete list) makes the document incomplete.

### Text

- Author names and bylines stay in Latin, including a long author line and a comma-separated author list.
- A title the model echoes, including one with an extra subtitle such as `性能基准测试`, is sent again. The extra subtitle is not painted.
- `--system-prompt` appends text, or the contents of a file, to the system prompt. `--glossary` accepts `source=target` or a CSV file with `src,tgt`. `--translate-tables` translates table cell text; the default is still the caption only.

### Release binaries

- `.github/workflows/release-cli.yml` builds `rpt` for Linux x86_64 and aarch64, glibc and musl. A version tag attaches those tarballs to the GitHub Release.

## 0.1.4 — 2026-10-22

Layout and formula painting since 0.1.3. The C/C++ SDK version is the Cargo workspace version.

### Formulas

- Display equations stay in their original glyphs. Inline math stays in the sentence as one atom, including a formula the sentence could not name and a placeholder inside parentheses.
- Subscripts and superscripts travel with their base. A leftover source glyph is not painted again. A closing brace the line groups skipped is written back. Equation digits stay on the baseline, and a subscript digit is not treated as a contents page number.
- Formula rules move or blank with the glyphs they belong to. A display sum no longer pins the paragraph in English. Short formulas sit on the line above, and a math-dense line keeps its superscripts.
- The Adam paragraph translates with `warmup_steps` intact.

### Tables, captions, and footnotes

- Table cells stay in the original text. Each caption is translated as one sentence and stays in its column.
- Each footnote is its own paragraph on its own baseline, and the footnote rule moves with the note. Numbered footnotes stay on their page.

### Type and coverage

- Chinese defaults to Songti, with titles in Song Bold. Subsets are built in Rust and stay paintable in Windows viewers. Each subset font has its own name.
- Body paragraphs stay flush left. Titles, centered notices, and author columns keep their alignment, and author marks hang off the name.
- Source numbers, decimals, and heading spaces stay intact. A sentence that crosses a page stays in Chinese. Institution names and Latin affiliations are not treated as unfinished paragraphs.
