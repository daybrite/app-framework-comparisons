# Transcribing Speech to Text

## Completed Project

Explore the completed project for [Transcribing Speech to Text](https://developer.apple.com/tutorials/app-dev-training/transcribing-speech-to-text).

## SwiftUI reference for Scrumdinger

Apple's app uses SwiftUI for navigation, forms and the meeting timer, and SwiftData
for saved scrums and history. The three Swift packages in [TutorialResources](TutorialResources/)
supply the themes, timer and speech transcription. The [scrum list](Scrumdinger/Views/ScrumsView.swift)
and [detail view](Scrumdinger/Views/DetailView.swift) are the starting points for the Day port.

Open `Scrumdinger.xcodeproj` in Xcode, select the Scrumdinger scheme and run on an
iPhone with iOS 18.2 or later. A fresh install has an empty list. Use **+** to
enter the [comparison data](../README.md#matching-the-screens), or open
the ScrumsView preview in Xcode to see Apple's sample data immediately.

To build for the simulator from this directory without signing, run

```sh
xcodebuild -project Scrumdinger.xcodeproj -scheme Scrumdinger \
  -configuration Debug -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath build CODE_SIGNING_ALLOWED=NO build -quiet
```

## Source and license

This directory contains `TranscribingSpeechToText/Complete/` from
[Apple's tutorial archive](https://developer.apple.com/tutorials/downloads/com.apple.app-dev-training/TranscribingSpeechToText.zip).
Only this README has been extended. The project, code, assets and
[Apple license](LICENSE/LICENSE.txt) are unchanged.

The archive's SHA-512 matches the checksum in [Apple's lesson metadata](https://developer.apple.com/tutorials/data/tutorials/app-dev-training/transcribing-speech-to-text.json).

```text
3d36dd185a2054176b45056fe6a249d40760a2231ab0f3f8397beca48681b694e93a752a30af65656e969f9ecd21e68cdaeb77e81bd6ab22c4db2760b53e8409
```
