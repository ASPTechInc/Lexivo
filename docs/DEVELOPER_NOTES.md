## Table of Contents

- [Overview](#overview)
- [Basic Rust concepts](#basic-rust-concepts)
- [Project-specific patterns](#project-specific-patterns)
- [Android build optimisation](#android-build-optimisation)
- [JNI feedback bridge](#jni-feedback-bridge)
- [Useful commands for developers](#useful-commands-for-developers)
- [Using a different GitHub account from VS Code](#using-a-different-github-account-from-vs-code)
- [Updating application version notes](#updating-application-version-notes)
- [Releasing the application notes](#releasing-the-application-notes)
- [Resizing application logo for Android compatibility](#resizing-application-logo-for-android-compatibility)
  - [Creating the adaptive icon structure](#create-adaptive-icon-structure)
  - [Using GIMP to resize the logo](#using-gimp-to-resize-the-logo)
- [Test GitHub workflows locally](#testing-github-workflows-locally)
- [Stop tracking files in Git](#stop-tracking-files-in-git)
- [Enable GitHub pages](#enable-github-pages)
- [Convert .mp4 to .gif](#convert-mp4-to-gif)
- [Update or regenerate gradle-daemon-jvm properties](#update-or-regenerate-gradle-daemon-jvm-properties)
- [Rewriting commit history](#rewriting-commit-history)

---

## Overview

This document provides an overview of the Rust concepts and project-specific patterns used in 
Lexivo to help new developers get up to speed quickly.

It
complements what is documented in the [README](/README.md).

The [RUST_PROGRAMMING_TUTORIAL.md](/docs/RUST_PROGRAMMING_TUTORIAL.md) outlines how to programme using Rust.

---

### Basic Rust concepts

#### `struct` (Structure)

A `struct` is a custom data type that lets you group together related values. In Lexivo, the most 
important struct is `LexivoApp` (found in `src/app.rs`), which holds the entire state of the game 
(scores, current puzzle, settings, etc.).

#### `enum` (Enumeration)

Enums allow you to define a type by enumerating its possible variants. We use them for states 
that are mutually exclusive:

- `Difficulty`: Easy, Medium or Hard.
- `Screen`: Which view is currently active (Start, Game, Settings).
- `GameMode`: QuickPlay or DailyChallenge.

#### `impl` (Implementation)

`impl` blocks are where you define the functions (methods) associated with a `struct` or `enum`.

- `impl LexivoApp`: Contains the logic for checking answers, starting games and updating the state.
- `impl eframe::App for LexivoApp`: Implements the required interface for the UI framework to 
  draw the application and save its state.

#### `mod` (Module)

Modules help organise code into different files.

- `pub mod app;` in `lib.rs` tells Rust to look for a file named `app.rs` and make its contents 
  available.
- `#[cfg(test)] mod app_tests;` defines a module that only exists when running tests.

#### `use crate::...`

The `crate` keyword refers to the root of the current project.

- `use crate::types::Difficulty;` means "go to the project root, find the `types` module and 
  import the `Difficulty` enum."

---

## Project-specific patterns

### UI/Logic split (`include!`)

To keep the code manageable, we've split the main application file:

- **`src/app.rs`**: Contains the "Business Logic" — state definitions, data loading and game rules.

- **`src/app_ui.rs`**: Contains the "View" — how the buttons, labels and tiles are actually drawn 
  on the screen.

- We use `include!("app_ui.rs");` at the bottom of `app.rs` to merge them during compilation, 
  allowing the UI code to access private fields of the application state without complex boilerplate.

### Data persistence (`serde`)

The `#[derive(Deserialize, Serialize)]` attribute on our structs allows them to be automatically 
converted to and from JSON. This is how Lexivo saves your high scores and settings to your device 
between sessions.

### The "Daily seed" system

Daily challenges need to be the same for everyone on a given day. We achieve this by:

1. Taking the current Unix timestamp.
2. Calculating how many days have passed since 1970.
3. Using that number as a "Seed" for our Random Number Generator (RNG).
   This ensures that `shuffle_slice` always produces the same puzzle order for every player 
   until the next day starts.

### Cross-platform bridging

Lexivo is a "Native" application on Android but written in Rust.

- **`src/lib.rs`**: Contains the `android_main` entry point.
- **`src/platform_feedback.rs`**: Uses the `jni` (Java Native Interface) crate to talk to the 
  Java-based `FeedbackBridge.java` for things like haptic feedback (vibration) which Rust cannot 
  easily do directly on Android.

---

## Android build optimisation

Building Rust for all four Android ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`) on every 
Gradle sync or build can be very slow. We've implemented several optimisations:

### Single ABI development builds

In `gradle.properties`, we've enabled `singleAbiDev=true`. This tells Gradle to:

1. **Detect** the ABI of the currently connected device via ADB.
2. **Filter** the build to only compile Rust for that specific architecture.
3. **Strip** other ABIs from the final APK to keep it small during development.

If auto-detection fails, you can override it in `gradle.properties` (e.g., `devAbi=x86_64`) or 
via the command line:

```bash
./gradlew assembleDebug -PsingleAbiDev=true -PdevAbi=x86_64
```

### Build lifecycle hooking

We don't manually run `cargo-ndk`. Instead, the `app/build.gradle` defines custom `Exec` tasks 
that are hooked into the standard Android lifecycle (`preDebugBuild` and `preReleaseBuild`). This 
ensures that the Rust shared libraries are always up-to-date before the APK is packaged.

---

## JNI feedback bridge

Because Lexivo is a `NativeActivity` application, the main entry point is Rust. However, certain Android 
APIs (like `Vibrator` or `MediaPlayer`) are easier to use from Java.

1. **Rust side (`src/platform_feedback.rs`)**: Uses the JNI crate to find the `FeedbackBridge` 
   class, attach to the JVM and call static methods.
2. **Java side (`FeedbackBridge.java`)**: A pure Java class that handles the heavy lifting of 
   talking to Android System Services. It uses `AssetFileDescriptor` to play sounds directly from 
   the APK assets without extraction.

---

## Useful commands for developers

- **Format everything**: `cargo fmt`
- **Check for common mistakes**: `cargo clippy`
- **Run all tests**: `cargo test`
- **Build for Android**: `cd android && ./gradlew assembleDebug`

---

---

## Using a different GitHub account from VS Code

The GitHub CLI (`gh`) and VS Code store their logins separately, so `gh` and Git can use one account while VS Code
stays signed in to another.

1. In your browser, sign in to GitHub as the account that has access to this repository. Then log in with `gh` and make
   Git use that login:

   ```bash
   gh auth login --hostname github.com --git-protocol https --web
   gh auth setup-git
   ```

2. Check the account. The remote should start with `https://github.com/`; with `git@github.com:`, your SSH key decides
   the account instead.

   ```bash
   gh auth status
   git remote -v
   ```

3. Set the commit author for this repository only, because logging in does not change it:

   ```bash
   git config user.name "Your Name"
   git config user.email "you@example.com"
   ```

If Git still uses the wrong account:

- **VS Code supplies a separate login:** add these to your VS Code _user_ settings (not `.vscode/`) and open a new
  terminal. Extensions stay signed in.

  ```json
  "github.gitAuthentication": false,
  "git.terminalAuthentication": false
  ```

- **A token overrides `gh`:** if `gh auth status` mentions `GH_TOKEN` or `GITHUB_TOKEN`, run
  `unset GH_TOKEN GITHUB_TOKEN` and remove it from your shell's startup file.
- **`gh` has several accounts:** choose one with `gh auth switch --user USERNAME`.

---

## Updating application version notes

To update the application to a higher version:

1. Insert a new entry in the [CHANGELOG.md](/CHANGELOG.md) for the new application version.
2. In [application's build.gradle](/android/app/build.gradle) file, increment `versionCode` to the next number
   and update `versionName` with the new version of the application.
3. Add a text file to the `changelogs` directory for the Fastlane metadata in
   [fastlane/metadata/android/en-GB/changelogs](/fastlane/metadata/android/en-GB/changelogs). The
   name of the text file should be a number higher than the current number of the existing text
   file.

---

## Releasing the application notes

A keystore is used to store the signing key required for Android application releases.

### Create a keystore file

> Replace `keystore.jks` and `key-alias` with your desired values.

```bash
keytool -genkeypair \
  -v \
  -keystore keystore.jks \
  -alias key-alias \
  -keyalg RSA \
  -keysize 2048 \
  -validity 10000
```

### Encode the keystore file

The decoding of the file occurs in the GitHub repository workflow.

> Replace `keystore.jks` and `keystore.base64` with your file names.

```bash
base64 -i keystore.jks | tr -d '\n' > keystore.base64
```

### Update the example keystore file in the project

Rename the example keystore file [keystore.properties.example](/android/app/src/keystore.properties.example)
to `keystore.properties`. Then, update the values of the variables - `storeFile`, `storePassword`,
`keyAlias` and `keyPassword` with the values used above.

### Create environment secrets in GitHub repository

In **Settings --> Environments**, create an environment called `release` and add the following secrets
to it. Do not add them as repository secrets because the approval described in the next section only
protects secrets stored in the `release` environment. Their values should match the values used above.

```txt
KEY_ALIAS
KEY_PASSWORD
KEYSTORE_CONTENT
KEYSTORE_FILE_NAME
KEYSTORE_PASSWORD
```

### Require approval for each release

With this, the signing key cannot be used until a reviewer agrees, even if someone manages to push a tag. In
**Settings --> Environments --> release**:

1. Tick **Required reviewers**, add yourself (and anyone else who may approve) and save.
2. Leave **Prevent self-review** off if you are the only maintainer. Otherwise, you could not approve your
   releases.
3. Untick **Allow administrators to bypass configured protection rules**.
4. Under **Deployment branches and tags**, choose **Selected branches and tags** and add a tag rule `v*`.

After you push a version tag, the workflow stops at **Waiting for review**. Open it under **Actions**,
check that the tag and commit are yours, then choose **Review deployments --> release --> Approve and
deploy**.

### Create application release

Push a tag matching the pattern `v*` to the `main` branch. The
[release.yml](/.github/workflows/release.yml) GitHub workflow will then automatically build the
release APK and bundle, sign them using the provided keystore and upload the artefacts.

Example tag for a release:

```bash
git checkout main
git tag v1.0.0
git push origin v1.0.0
```

#### Rebuild an existing tag

> Replace v1.0.0 with the actual tag version. Ensure that all commits has been pushed to GitHub
> before running the command below so that the tag would include the latest changes

```bash
git tag -f v1.0.0 && git push origin v1.0.0 --force
```

---

## Resizing application logo for Android compatibility

### Create adaptive icon structure

The **`ic_launcher.xml` and `ic_launcher_round.xml` are the adaptive-icon definitions**, while 
the actual white background and padded logo live separately in your project.

A typical structure is:

```text
app/
└── src/
    └── main/
        └── res/
            │
            ├── drawable/
            │   └── ic_launcher_foreground.png   ← or a XML file
            │
            ├── mipmap-anydpi-v26/
            │   ├── ic_launcher.xml
            │   └── ic_launcher_round.xml
            │
            └── mipmap-.../
            │    └── legacy PNG icons like mipmap-mdpi/ic_launcher.png etc
            │
            ├── values/
            │   └── colours.xml    ← includes a colour resource for ic_launcher_background
```

#### Step 1. Create `ic_launcher.xml`

Create:

```text
app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml
```

Put this inside:

```xml
<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background" />
    <foreground android:drawable="@drawable/ic_launcher_foreground" />
</adaptive-icon>
```

---

#### Step 2. Create `ic_launcher_round.xml`

Create:

```text
app/src/main/res/mipmap-anydpi-v26/ic_launcher_round.xml
```

Put the **same thing** inside it as the previous step:

```xml
<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background" />
    <foreground android:drawable="@drawable/ic_launcher_foreground" />
</adaptive-icon>
```

The distinction is that Android may use `ic_launcher` for the normal icon and `ic_launcher_round` 
where a launcher specifically requests the round variant.

---

#### Step 3. Create a white background for the application icon

Create:

```text
app/src/main/res/values/colours.xml
```

Place this inside of it:

```xml
<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="ic_launcher_background">#FFFFFF</color>
</resources>
```

So:

```text
@color/ic_launcher_background
          │
          ▼
    #FFFFFF
```

This gives the adaptive icon a **white background**.

---

#### Step 4. The foreground i.e. the logo with transparent padding around it

Create:

```text
app/src/main/res/drawable/ic_launcher_foreground.png
```

For example:

```text
res/
└── drawable/
    └── ic_launcher_foreground.png
```

That PNG should contain **your logo with transparent space around it**.

Refer to [Using GIMP to resize the logo](#using-gimp-to-resize-the-logo) to properly size your logo within the 512 × 512 PNG.

For example, imagine a PNG that is 512 × 512.

Don't make the logo occupy all 512 × 512:

```text
┌─────────────────────┐
│█████████████████████│
│█████████████████████│
│█████████████████████│
│█████████████████████│
└─────────────────────┘
```

Instead, make the actual logo smaller to about 350 x 350 size:

```text
┌─────────────────────┐
│                     │
│                     │
│       ███████       │
│      █████████      │
│       ███████       │
│                     │
│                     │
└─────────────────────┘
```

The transparent area is intentional.

Then:

```xml
<foreground android:drawable="@drawable/ic_launcher_foreground" />
```

means:

> Take this image and put it on top of the white background.

---

#### Step 5. What about the existing `mipmap-*` PNGs?

This is the part that can be confusing.

You may currently have:

```text
mipmap-mdpi/ic_launcher.png
mipmap-hdpi/ic_launcher.png
mipmap-xhdpi/ic_launcher.png
mipmap-xxhdpi/ic_launcher.png
mipmap-xxxhdpi/ic_launcher.png
```

Those are **legacy launcher icons**.

The adaptive icon:

```text
mipmap-anydpi-v26/ic_launcher.xml
```

is used on **Android 8.0/API 26 and newer**.

The `-v26` is significant:

```text
mipmap-anydpi-v26
              ↑
         Android 8+
```

For older Android versions, the PNGs are used.

So if you want your application to look correct on **older Android versions too**, you should 
update the legacy PNGs as well.

But you don't necessarily need to manually create five different logos.

You can generate the appropriate density PNGs from your source artwork.

---

#### Step 6. Important note: Adaptive icons have a "safe zone"

Android adaptive icons aren't simply:

```text
┌───────────────┐
│               │
│     LOGO      │
│               │
└───────────────┘
```

The launcher can apply different masks:

```text
       square
    ┌───────────┐
    │           │
    │   LOGO    │
    │           │
    └───────────┘

       circle
       ╭───────╮
      /         \
     |   LOGO    |
      \         /
       ╰───────╯

    rounded square
    ╭───────────╮
    │           │
    │   LOGO    │
    │           │
    ╰───────────╯
```

The launcher controls the final mask.

Therefore, your logo needs sufficient padding so that it remains visually comfortable under 
different masks.

---

### Using GIMP to resize the logo

A 512×512 size logo or of any other size can be resized with GIMP while keeping the canvas at 
512×512 while making the actual logo smaller by adding transparent padding around it. It can be 
done using GIMP.

#### Expected result

Start with:

```text
512 × 512 PNG
┌──────────────────────────────┐
│                              │
│      ██████████████████      │
│      ██████████████████      │
│      ██████████████████      │
│                              │
└──────────────────────────────┘
```

Make it something like:

```text
512 × 512 PNG
┌──────────────────────────────┐
│                              │
│                              │
│          ████████            │
│          ████████            │
│          ████████            │
│                              │
│                              │
└──────────────────────────────┘
```

The area around the logo remains **transparent**.

Then Android puts that foreground over the white background.

#### Step 1. Open your logo in GIMP

In GIMP:

**File → Open**

Select your 512×512 PNG.

First check:

**Image → Image Properties**

You should see:

```text
Width: 512 px
Height: 512 px
```

---

#### Step 2. Make sure the image has transparency

Look at the Layers panel.

Right-click your logo layer.

If you see:

**Add Alpha Channel**

click it.

If you instead see:

**Remove Alpha Channel**

then the layer already has transparency.

---

#### Step 3. Duplicate the original layer

Before changing anything, duplicate the layer to have a backup if anything goes wrong:

**Layer → Duplicate Layer**

You'll now have something like:

```text
Layers
────────────────────
Logo copy       ← work on this
Logo            ← original backup
────────────────────
```

You can hide the original layer by clicking its eye icon.

---

#### Step 4. Scale the logo itself using Layer

Select the logo layer and use:

**Layer → Scale Layer**

You'll get a dialogue.

If your current logo layer is 512×512, you can change it to something smaller.
350 px x 350 px is the recommended resize option.

For example:

```text
Width: 350 px
Height: 350 px
```

Make sure the **chain/link icon is locked**, so the aspect ratio stays correct.

Then click:

**Scale**

Now your logo layer is 350×350.

---

#### Step 5. Centre the smaller logo

Use:

**Layer → Layer to Image Size**

This makes the layer's canvas 512×512 again while preserving the smaller logo.

Then use:

**Alignment Tool**

or manually position the logo in the centre.

An easier method in recent GIMP versions is:

**Tools → Transform Tools → Align**

Select the logo layer and align it:

```text
Horizontal: Centre
Vertical: Centre
```

You want:

```text
512 × 512 canvas

┌──────────────────────────────┐
│                              │
│                              │
│           ██████             │
│          ████████            │
│           ██████             │
│                              │
│                              │
└──────────────────────────────┘
```

---

#### Step 6. Alternatively, use GIMP's Scale Tool

Select the **Scale Tool**:

**Tools → Transform Tools → Scale**

Then click on your logo.

You can interactively shrink it.

For example, start with:

```text
512 × 512
```

and experiment with:

```text
400 × 400
350 × 350
300 × 300
```

until the visual size looks right.

Remember: **the actual logo doesn't necessarily need to be a particular pixel size**. What matters 
is how large it appears once Android applies its launcher mask.

---

#### Step 7. Important: Don't make the white background part of the PNG

This is particularly important for the adaptive icon setup.

Your final foreground PNG should look like:

```text
ic_launcher_foreground.png

512 × 512

┌──────────────────────────────┐
│                              │
│                              │
│           YOUR               │
│           LOGO               │
│                              │
│                              │
└──────────────────────────────┘

       transparent
```

**Not:**

```text
┌──────────────────────────────┐
│            WHITE             │
│                              │
│           LOGO               │
│                              │
│            WHITE             │
└──────────────────────────────┘
```

The white comes from:

```xml
<background android:drawable="@color/ic_launcher_background" />
```

---

#### Step 8. Export it from GIMP

Once you're happy with the size:

**File → Export As**

Name it:

```text
ic_launcher_foreground.png
```

Put it in:

```text
app/src/main/res/drawable/
```

So you have:

```text
app/
└── src/
    └── main/
        └── res/
            └── drawable/
                └── ic_launcher_foreground.png
```

When exporting, make sure you're keeping the **alpha/transparency**.

If GIMP shows an option related to saving transparency, don't remove it.

---

#### Step 9. What size should the logo be?

For a 512×512 foreground, start around:

##### Option A — moderately small

```text
Logo: ~350 × 350
Canvas: 512 × 512
```

##### Option B — noticeably smaller

```text
Logo: ~300 × 300
Canvas: 512 × 512
```

##### Option C — quite small

```text
Logo: ~250 × 250
Canvas: 512 × 512
```

---

### Using Android Studio's image asset studio

1. Right-click on the `res` folder.

2. Select New > Image Asset.

3. For Path, select your high-quality source image (the one in drawable or on your computer).

4. Under the Foreground Layer tab, use the Scaling slider.
   
   ◦ Slide it to the left (e.g., to 60% or 70%) to make the logo look smaller.
   ◦ Android Studio will show you a "Safe Zone" circle to make sure your logo doesn't get cut off.

5. Click Next and then Finish.

---

## Testing GitHub workflows locally

[**`act`**](https://github.com/nektos/act) is used to test workflows locally without pushing to 
GitHub or using any actions runner credits. It reads your `.github/workflows/` files and runs them 
locally inside Docker containers. It provides a full emulation of GitHub Actions runner 
environments right on your computer.

### Installation
- **macOS (Homebrew)**
  ```bash
  brew install act
  ```
- **Linux**
  ```bash
  curl -s https://raw.githubusercontent.com/nektos/act/master/install.sh | sudo bash
  ```
- **Windows (Chocolatey / Scoop)**
  ```bash
  choco install act
  # or
  scoop install act
  ```
### Add to path
  ```bash
  echo 'export PATH="$HOME/bin:$PATH"' >> ~/.bashrc
  source ~/.bashrc
  ```

### Create hidden files

Create these files in the project root directory.

.env
```bash
# Contents of .env
ANDROID_HOME=/<path-to-directory>/Android/Sdk
```

.secrets
```bash
# Contents of .secrets
GITHUB_TOKEN=<github-personal-access-token>
```

.vars
```bash
# Contents of .vars
ANDROID_HOME=/<path-to-directory>/Android/Sdk
```

### Add your user to the docker group

  ```bash
  # Add your user to the docker group
  sudo usermod -aG docker $USER
  
  # Install 'newgrp' command
  sudo apt install util-linux-extra
  
  # Apply the group changes
  newgrp docker
  
  # Verify the fix
  docker ps
  ````

> If changes do not take effect, log out and log back in

### Common commands

>Alternatively, the `act` command can be executed as `~/bin/act`

1. **List all available actions/jobs in your workspace:**
   ```bash
   act -l
   ```
2. **Run the entire workflow (simulating a `push` event):**
   ```bash
   act
   ```
   
3. **Run a specific job only (e.g., the `check` job from your `rust.yml`):**

   ```bash
   # Run 'check' job from 'rust.yml' workflow
   act -j check -W .github/workflows/rust.yml
   
   # Run 'build' job from 'ci.yml' workflow
   act -j build -W .github/workflows/ci.yml
   # OR (Recommended for Android builds)
   # Map your host SDK to a neutral internal path to avoid permission/path issues
   act --env-file .env --container-options "-v /<path-to-directory>/Android/Sdk:/opt/android-sdk" --env ANDROID_HOME=/opt/android-sdk -j build -W .github/workflows/ci.yml
   
   # Run 'test' job from 'ci.yml' workflow
   act -j test -W .github/workflows/ci.yml
   # OR
   act -s GITHUB_TOKEN=your_token_here -j test -W .github/workflows/ci.yml
   # OR (Recommended for Android tests)
   act --env-file .env --container-options "-v /<path-to-directory>/Android/Sdk:/opt/android-sdk" --env ANDROID_HOME=/opt/android-sdk -j test -W .github/workflows/ci.yml
   
   # Run 'fmt' job from 'rust.yml' workflow
   act -j fmt -W .github/workflows/rust.yml
   
   # Run 'trunk' job from 'rust.yml' workflow
   act -j trunk -W .github/workflows/rust.yml --rm
   
   # NOTE: If you get "DNS error" or "Name resolution failure", you may need to 
   # configure your Docker daemon's DNS or use a different network mode.
   # act -j trunk -W .github/workflows/rust.yml --rm --network host
   
   # Run 'build' job from 'release.yml' workflow
   act --secret-file .secrets --container-options "-v <path-to-android-sdk>/Android/Sdk:/opt/android-sdk" --env ANDROID_HOME=/opt/android-sdk -j build -W .github/workflows/release.yml
   
   # Run 'clippy' job from 'rust.yml' workflow
   act -j clippy -W .github/workflows/rust.yml
   
   # Run 'release.yml' workflow in dryrun mode
   act --secret-file .secrets --container-options "-v <path-to-android-sdk>/Android/Sdk:/opt/android-sdk" --env ANDROID_HOME=/opt/android-sdk -n -W .github/workflows/release.yml
   ```
   
4. **Dry run (to see what steps would run without executing them):**
   ```bash
   act -n
   ```

> [!NOTE]
> Given that `act` uses Docker containers to run workflows, you will need to have **Docker** 
> (or an alternative like Podman) installed and running on your machine.

---

## Stop tracking files in Git

The command, `git rm -r --cached <name-of-file-or-directory>` will remove the specified file or 
folder from Git's index (the staging area) without deleting the actual files from your computer.

>The commands must be executed in the project root directory

```bash
# e.g. This command will stop tracking the build/ folder 
# since it is already being tracked

git rm -r --cached build/
# OR, if there are other build/ folders (like app/build/) that are also being tracked, run:
# git rm -r --cached **/build/

# Commit the change
git commit -m "Stop tracking build/ directory"
```

---

## Enable GitHub Pages

The [pages.yml](/.github/workflows/pages.yml) GitHub workflow creates the `gh-pages` GitHub branch and pushes files to it.

Follow these steps to enable GitHub Pages for the repository, 

1. Go to the GitHub repository: https://github.com/ASPTechInc/Lexivo.
2. Click on **Settings** (the gear icon).
3. In the left sidebar, click on **Pages** (under the "Code and automation" section).
4. Under **Build and deployment** > **Branch**:
    - Select `gh-pages` from the dropdown menu.
    - Select `/(root)` as the folder.
5. Click `Save`.
   GitHub will automatically trigger a hidden workflow called `pages-build-deployment`. It
   can be viewed in the `Actions` tab.
   

After following these steps, go to the GitHub page, https://asptechinc.github.io/Lexivo. A 404 error message will be displayed if the repository is private or an issue occurred.

---

## Convert MP4 to GIF

### Install ffmpeg & gificle

- Linux (Ubuntu/Debian): `sudo apt update && sudo apt install ffmpeg gifsicle`
- macOS: `brew install ffmpeg gifsicle`
- Windows: Install via `winget install ffmpeg` or download from [ffmpeg.org](https://ffmpeg.org/).

```bash

ffmpeg -i input.mp4 -vf "fps=15,scale=720:-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse" output.gif

# Lossy compression
gifsicle -O3 --lossy=80 output.gif -o optimised.gif
```

### Insert GIF in README.md

```html
<p align="center">
    <img src="optimised.gif" width="600" alt="Application demo">
</p>
```

---

## Update or regenerate gradle-daemon-jvm properties

```bash
./gradlew updateDaemonJvm --jvm-version 17
```

---

## Rewriting commit history

```bash
# Install git-filter-repo
python -m venv .venv
source .venv/bin/activate
pip install git-filter-repo

# Rewrite commit history
# GitHub name: ASPTechnologies Incorporation
# GitHub email: 318654411+ASPTechInc@users.noreply.github.com
cat > /tmp/mailmap <<'EOF'
ASPTechnologies Incorporation <318654411+ASPTechInc@users.noreply.github.com> <commit-hash+<other-github-username>@users.noreply.github.com>
EOF
git filter-repo --mailmap /tmp/mailmap --force
git remote add origin https://github.com/ASPTechInc/ClearNet.git   # filter-repo removes the remote


# Check it then, force-push:
git log --format='%an <%ae>' | sort | uniq -c
git fetch origin
git push --force-with-lease origin main
git push --set-upstream origin main
git stash pop
```

---