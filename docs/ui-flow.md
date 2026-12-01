# Auto Play UI flow

UI identity was checked against the installed English localization bundle
`localization_language_english_0697432b64f187221c825fb1c24a95d6.bundle`.
Keys identify semantics independently of the selected language.

| Key | English caption | Owner / action |
| --- | --- | --- |
| `UniversalRewardView_Title_ProgressRoad` | Progress Reward | Foreground UniversalRewardView |
| `Key_9534`, `Key_10062` | Get Reward | UniversalRewardView.U_CollectButtonPressed() |
| `Key_11106` | Now available: | ProgressRoadPointInfoView.Hide() |
| `Key_0302`, `Key_15515` | Continue | Active result or progression controller |
| `Key_0120`, `Key_3915`, `Key_7438` | OK | Native result reward confirmation |
| `Key_0185`, `Key_5208` | Quit | NetworkStartTableNGUIController.HandleContinue_GoToLobbyButton() |

Resolve active controllers and their authored callbacks rather than searching all
scene objects for a caption. A title can belong to a modal above another active
controller. Universal reward collection takes priority over Progress Road, match
results, lobby navigation, and recovery. Collect only when its authored collect
button container is active; otherwise wait for the native animation.

Tournament and classic matchmaking retain their own preparation handlers. The
reward/modal layer is common. The new-room table alone never authorizes Quit;
results or a completed progression-reward flow must have been observed, and
that marker resets on lobby/hub entry and disabling Auto Play.

Reference UI descriptions:
- https://support.pixelgun3d.com/hc/en-us/articles/30853079947933-What-is-Progress-Road
- https://support.pixelgun3d.com/hc/en-us/articles/30907398502173-Tournament

The localization and metadata establish the UI ownership and callback names.
Runtime acceptance still requires checking a full reward -> Quit -> new-search
cycle in each supported mode; unit tests alone do not establish that behavior.
