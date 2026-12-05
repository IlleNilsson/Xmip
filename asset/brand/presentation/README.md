# Xmip presentation material

The English, self-guided Xmip overview for CEOs, CIOs, developers and operators,
and the Reference Environment deck beside it. This directory is the working
home for the overview's both formats. Revise them together.

## View

- [PowerPoint: 16 slides](Xmip-overview_en-US.pptx)
- [Animated video: about 11 minutes](Xmip-overview_en-US.mp4)
- [Video captions](Xmip-overview_en-US.srt)
- [The Reference Environment, PowerPoint: 4 slides](Xmip-reference-environment.pptx):
  the nodes Xmip's tests and demos run, the functions beside the message
  path, the machines and four ways to run one plan. Every node in it is optional; Xmip
  runs on one node with all roles. Its shapes and tables are editable. It
  draws the file of its name,
  `test/core/system-test/configuration/Xmip-reference-environment.xmip`,
  which declares the cluster's short name (ADR-0028, amendment 2026-11-28).

The media uses Git LFS. After cloning, run `git lfs pull` to obtain the actual
files. Narration, flex poses and accessibility notes were updated on 2026-11-07.
On 2026-11-22 the node roles, the parts around the nodes and the five ways to
run one plan were added, and the integration path replaced the Application
section in both formats. On 2026-11-23 the story, the deck, the video and its
captions took the System Tests and the Systems Tests, and containers as the
sixth way to run the plan. On 2026-11-24 the overview was rebuilt as one
design in both formats: sixteen scenes, each with one message in large type
and a figure or a screenshot, current content, recorded figures, and the
video rendered from the deck's own slides; both decks count four ways to run
the plan, local processes, containers, virtual machines and physical
machines, the hypervisors being the virtual machines' (ADR-0015, amendment
2026-11-24). On 2026-11-25 *One order through Xmip* became one order followed
to completion, an example flow like one Xmip's own tests run and longer than
the System Tests': a Work Process Instance per order counting, in values of
its own, the lines ordered, delivered and accepted, every party's message
brought to it by a Correlation on the order number, goods shipped in parts, a
deadline of thirty days, and the operator's Instances view (ADR-0066,
amendment 2026-11-25; the owner, 2026-11-25: "In the presentation and video,
the work steps are too simplistic" and "Better scenario, a completion. Goods
can be shipped in parts"); and *Measured* counts 70 of the 88 transports
(ADR-0015, amendment 2026-11-25). The two scenes were voiced again, the other
fourteen tracks kept as they were, and the deck, the video and its captions
built again. The order example now also shows payment or an accepted promise
to pay, followed by factory production or fulfillment from warehouse stock.
Its title, diagram and narration explicitly identify an illustrative business
flow; its business steps and thirty-day deadline are choices for this example.
Slide 3, its voice track, accessibility notes and the video captions agree.
Project source references record
the documentation used, rather than a promise of release readiness.

On 2026-11-28 the narration was revised throughout while retaining its detailed
explanations. The measured transport count is 86 of 88 as of that date. TOML uses
the project's stated “tom-el”; technical initialisms use distinct letter names.
Pronunciation distinguishes verbs such as “records” and “present” from nouns.
The owner subsequently selected Microsoft Emma and Brian, approving their natural
pitch and Brian at four percent faster. These replace the earlier voices and pitch
processing. Both hosts have matched loudness; Emma speaks first.

On 2026-12-05 both formats and the Reference Environment deck were brought to
the estate's state of that day (the owner, 2026-12-05: *The presentation and
video have to be updated to current status.*). A primary of Xmip Storage
stopped in order hands over and waits for as long as it hears its standby
working (ADR-0056); the System Tests and the Systems Tests each run as local
processes, in containers and on virtual machines; the web and the desktop
show the same ten views, Instances among them; Audit, Dead Messages and
Regulation are the Reports available; every sign-in mechanism is a module of
its own that checks an identity coming in and presents one going out
(ADR-0019, ADR-0068); the decision records number 76; the two Send Ports to
the ERP require the executing node's erp-direct; and the getting-started
guide ends with a file carried from one folder to another while the web view
watches. The Reference Environment deck names the cluster CRE, every machine
`XMIP-<name>` with its system and its most memory, the developer machines
XMIP-DEV01 and XMIP-DEV02, the operator machine XMIP-OP1 running the node OP1
and XMIP-DC01 as the way out for RX1 and TX3, as its file does. Scenes 8, 9,
11, 12, 13, 15 and 16 were voiced again with the same service, voices and
rates; the other nine tracks were kept as they were.

Later on 2026-12-05 the overview was made certain (the owner, 2026-12-05:
*I want the presentation and video to be certain. No more 'has to be built'
or 'has to be designed'*). The Reports scene shows the three Reports Xmip
has, Audit, Dead Messages and Regulation with GDPR, each with what it shows,
and no longer the ones not built; *Measured* counts the 86 transports in the
service, not 86 of 88; the closing drops its general-availability sentence
and its *not GA yet*. Scenes 12, 15 and 16 were voiced again with the same
service, voices and rates. `tools/prepare.ps1` refuses, in every mode, a
section whose shown or spoken text says what Xmip will do rather than what it
does.

That evening both decks were brought to the estate and to each other (the
owner, 2026-12-05: *Both presentations are lagging and are not equivalent.
Read up and redo*; *Make the presentation and video more graphical, use
logos and what not*). The overview takes the Reference Environment map as
its model: a new scene 7, *Xmip in the middle, from sender to receiver*,
draws the message path as the map does, Parties sending to RX nodes, EX1
between, TX nodes delivering to the Parties that receive, EXn doing all
three at low latency, and Xmip Storage beneath keeping every hand-over; it
takes the place of the Storage scene, and *Configuration places work* moves
to scene 8. Scene 9 and the deck's last slide say the ways to run as the
owner said them: local processes the easiest, a container, a Hyper-V or
VMware machine or a physical one the same to Xmip, DSC creating the
environments, on Windows, macOS and Linux (ADR-0015, amendment 2026-12-05).
The operator scene shows the Windows desktop app over the Reference
Environment's running roll, cluster CRE, its status bar cropped off; the
decision records number 76. The Reference Environment deck's functions
slide lists the functions Xmip has, Events, Audit, Reports and Quests and
Retention, with no State column. Figures gained drawn icons and the logos
their owners allow: Rust, C# and C++ in scene 13, TOML in scene 5 and Tux in
scene 9. Windows, macOS, Hyper-V, VMware, the container engines and most
transports' owners allow no logo in a product's material without their
written permission, so they stay words. Scenes 7, 8, 9 and 11 were voiced
again.

A fresh reader then checked both decks against the estate and each other.
The Reference Environment runs three receiving and three sending nodes, not
three of each; the System Tests' runs on record are local processes and
containers; the phone app is Android's; external systems are Parties in both
decks; the message path spells out RX, EX, TX and DS, and the inner EXn of
the map became *More EX*, so EXn names the low-latency node alone. Scenes 7
and 9 were voiced again.

### Logo credits

Each logo is unmodified, its owner's, and implies no endorsement of Xmip.

- **Rust**: the Rust logo by the Rust Foundation, under
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), its white
  outline variant from the Rust artwork repository.
- **C#**: the .NET language icon from the .NET brand repository, provided to
  represent the .NET languages.
- **C++**: the Standard C++ Foundation's logo, used as its terms of use
  allow.
- **TOML**: the TOML logo, Copyright (c) Tom Preston-Werner, MIT License.
- **Tux**: by Larry Ewing (<lewing@isc.tamu.edu>) with The GIMP, vector by
  Garrett LeSage and IFo Hancroft. Linux® is the registered trademark of
  Linus Torvalds in the U.S. and other countries.

The figures of scenes 5, 9 and 13 carry their logos' credits in small print,
so the video shows them too; the slide notes repeat them.

## Edit

`story.toml` is the shared editorial source, in TOML. Each section is one
scene: its one message (`headline`, the slide's title), its body (`screen`),
its figure (`layout`, `["scene", "<figure>"]`) and the figure's alt text
(`alt`), its narration, its host selection and its project source references.
The PowerPoint is editable; carry textual corrections back into the story so
the video does not drift from it.

`assets/` holds four approved transparent character images: female and male
hosts, each welcoming and flexing. `audio/` holds their current voice tracks
and generated sentence timing. These PNGs and WAVs are generated assets.
The logo stays in [the brand directory](../README.md).

## Presentation conventions

- Explain Xmip through its own purpose and strengths. Do not name competitors,
  shame other products or users, or imply superiority through belittling comparisons.
- Xmip stands for **Cross OS Messaging & Integration Platform**. Declare the full
  name in both openings, including video narration and captions.
- Use English. Pronounce Xmip as **Smip**, one syllable.
- Keep the female voice as the reference for a warm, conversational pairing.
  The male voice should sound natural, clear and assured, with comparable loudness.
  Avoid exaggerated character acting and slowed or stretched speech.
- The female host speaks first and stands to the left of the male. A solo female
  host also stands on the left.
- Keep the hosts fictional, ageless, modest and plainly drawn. Avoid realism,
  glamour and sexualization. Pointed ears are not required.
- Keep belts in Xmip brand lime, `#75c93b`. Use warm white and charcoal for
  large areas, with restrained green accents.
- Use flex poses for open source, TOML, VS Code configuration, phone operations
  and cross-operating-system working. Do not turn these into exclusivity claims.
- Keep architecture, working capabilities and validation milestones accurate,
  while concentrating on what Xmip offers its audience.
- Be certain: say what Xmip does today. Nothing that has to be built or has to
  be designed, nothing not yet available, no plan and no general-availability
  date; what Xmip lacks is left out. `tools/prepare.ps1` refuses such words.
- Show a logo only where its owner's terms allow it in a product's material,
  unmodified and credited as those terms ask, on the slide and in
  [the logo credits](#logo-credits); otherwise write the name.
- Keep flex poses modest, with visible rounded biceps and restrained shoulders.
- Keep flex poses visual. Do not announce a "flex moment" in narration.
  Describe the poses in each affected slide's notes for accessibility; keep
  these descriptions in the story's `accessibility_notes` field.
- Review changed sections in both formats, including narration and captions.
  Keep slides understandable without a presenter.

## Authoring workflow

The editable PowerPoint and shared TOML story are the authoring masters.
Use the story's layout, screen text, narration and source references when
revising either format. The PNG artwork and WAV tracks can also be used in a
video editor. Retain the format, hosts and visual conventions above.

The repository does not track JavaScript or TypeScript publishing recipes.
A media-authoring session may generate temporary recipes in
`.ai-interaction/presentation/`, using the presentation skill or a media editor.
The project sources and approved media in this directory remain the durable inputs.
The Reference Environment deck is drawn the same way, through PowerPoint's COM
automation from PowerShell 7; the deck itself is its master.

Since 2026-11-24 each scene is drawn once, for both formats. The deck is built
from the story through PowerPoint's COM automation: the title and body are
PowerPoint text, the figure is drawn as SVG and placed as a PNG, and the
speaking host stands beside it. Each slide is then exported without its hosts,
and the video draws its animated hosts, captions and progress over that
export, so the two formats cannot drift apart. A title is at least 36 pt, body
text at least 20 pt, and no text in a figure under 16 pt on the slide. The
bottom band of every slide is where the video's captions run.

The media of 2026-11-22 were made this way. The deck was edited in PowerPoint
through its COM automation from PowerShell 7. The narration was generated with
kokoro-js on Node.js from the local model weights. The scenes were drawn on a
canvas and encoded in headless Microsoft Edge through Playwright. Loudness,
muxing and compression were done by ffmpeg called from PowerShell: H.264 High
at CRF 30, with AAC at 128 kb/s, 48 kHz stereo. A figure is placed as a PNG
drawn from its SVG by headless Edge, since an SVG inserted through automation
carries no fallback for viewers without SVG support. On 2026-11-23 the same
recipes ran on VS Code's own Node.js (`ELECTRON_RUN_AS_NODE`), with
playwright-core installed into the working area driving the installed
Microsoft Edge, never a downloaded browser.

Since 2026-12-05 the recipes are PowerShell 7 alone, with no JavaScript (the
owner, 2026-12-05: *PowerShell then, we do not use JavaScript.*). The
narration is requested from Microsoft Edge's online Read Aloud service, the
protocol the edge-tts package speaks, over .NET's own WebSocket client, a
scene at a time with its sentence boundaries. A figure is drawn from its SVG
to a PNG by the installed Microsoft Edge's own command line, headless. The
deck is brought to the story through PowerPoint's COM automation. The video is
drawn by ffmpeg filter graphs over the deck's exported slides: the hosts
overlaid where the slide places them, swaying and turning to their flex pose,
each scene fading in and out, the captions drawn from the sentence timing and
the progress bar beneath them; each scene is drawn losslessly and the whole
encoded once, H.264 High at CRF 30 in BT.709, with AAC at 128 kb/s, 48 kHz
stereo.

The preparation helper is PowerShell 7, reading the TOML through the estate
module's one reader. From the root:

```powershell
./asset/brand/presentation/tools/prepare.ps1 -Validate
./asset/brand/presentation/tools/prepare.ps1
```

Preparation checks project source references and writes temporary JSON transfer
data plus copies of matching voice tracks and host images into the working area.
JSON here is an interchange format; the tracked editorial source is TOML.
It does not reuse a voice track when its transcript differs from the story.

For replacement narration, retain the approved pronunciation and voice character.
How the voice says a written term is `pronunciation.toml`, beside the story:
each acronym or technical term the narration uses, its spoken form as
practitioners say it aloud, a project's own stated pronunciation first and
cited, the common convention otherwise and marked so. It is applied to the
narration before synthesis only, the longest term first and only as a whole
word; the slides and the captions keep the written form. A narration that uses
a term the lexicon lacks gets the term added before it is narrated.
The current tracks use Microsoft's en-US-EmmaMultilingualNeural (female) and
en-US-BrianMultilingualNeural (male). Emma uses the default rate; Brian is four
percent faster. Their natural pitch is unchanged. The voice identities and rates
are in `story.toml`. The owner authorized sending the complete narration to
Microsoft on 2026-11-28. Speech is generated a scene at a time, preserving sentence
context and natural pauses. Microsoft's sentence boundaries are checked against
the original script and used for captions, keeping written technical names.
The lexicon's optional `microsoft_spoken` overrides a term's general spoken form.
Both voices use two-pass
loudness normalization targeting -18 LUFS, a -2 dBTP ceiling and an 11 LU
loudness range. Retain the correct noun/verb stress in context, particularly
“records what happens,” “audit records,” and “reports present.”
Rebuild the video and captions whenever narration timing changes.
Voice tooling and intermediate service responses stay outside Git.
Place regenerated overview-narration-N.wav and overview-narration-N.json files
in the working area's build/ directory, with N starting at zero. Timing JSON
is an array of sentence objects containing text, start and duration in seconds.
Run `prepare.ps1 -CollectNarration` to validate and collect matching audio and
timing, then run preparation again before rendering.

Preparation refuses a story and `audio/timing.toml` with different numbers of
sections. When sections are added or removed, first re-index the voice tracks
and timing to the new order, giving a new section a placeholder caption that
preparation then asks to regenerate. To keep this directory untouched while
authoring, run an unchanged copy of it from `.ai-interaction/presentation/material/`;
the copy resolves the same repository root and working area.

Inspect slides and validate the PowerPoint package before replacing the tracked
deck. Review video playback, scene boundaries and captions before replacing the
MP4 and SRT. The current video was compressed after rendering; a new render need
not be byte-identical. Keep the short tracked filenames above.

Commit the story, changed media and both final formats together. Follow
[CONTRIBUTING.md](../../../CONTRIBUTING.md) for the repository workflow.
