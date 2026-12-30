You can distribute a **free, Apache 2.0 open-source desktop application through all three official app stores** while continuing to distribute the source code and standalone installers through GitHub.

The registration and distribution costs are surprisingly low.

## 1. App store comparison

| | Apple Mac App Store | Microsoft Store | Ubuntu App Center |
|---|---|---|---|
| Developer registration | $99/year | Free | Free |
| Free applications permitted | Yes | Yes | Yes |
| Apache 2.0 open source | Yes | Yes | Yes |
| Package format | Signed `.app` / `.pkg` | `.msix`, `.exe`, `.msi` | `.snap` |
| Application review | Manual | Certification process | Automated and, when necessary, manual |
| Binary hosting | Included | Included for MSIX | Included |
| Automatic updates | Yes | Yes, for MSIX | Yes |
| Code signing | Apple certificates | Free for MSIX | Snap Store signing |
| Company-branded listing | Yes | Yes | Yes |
| Sandboxing | Mandatory | Depends on packaging | Strict confinement preferred |

**Total standard developer registration cost: $99 per year for all three stores combined.** This excludes development infrastructure and any separately purchased signing certificates. Microsoft now offers free company and individual developer registration through its new onboarding process. [Microsoft Learn](https://learn.microsoft.com/en-us/windows/uwp/publish/account-types-locations-and-fees?utm_source=chatgpt.com)

## 2. Apple Mac App Store

**Register:** https://developer.apple.com/programs/

**Publishing portal:** https://appstoreconnect.apple.com/

### Steps

1. Enroll in the Apple Developer Program as an organization.
2. Provide your company's D-U-N-S number and complete verification.
3. Pay the $99 annual membership fee.
4. Register a unique application bundle identifier.
5. Compile the application on macOS using Apple's SDK and build tools.
6. Configure App Sandbox entitlements.
7. Sign the application using Apple-issued certificates.
8. Create the application listing in App Store Connect.
9. Upload the application using Xcode or Transporter.
10. Set the price to free.
11. Submit the application for review.
12. Release the application following approval.

Apple does not generally waive its developer fee simply because an application is open source. Certain nonprofit organizations, educational institutions and government entities can qualify for a waiver. [Apple Developer](https://developer.apple.com/help/account/membership/fee-waivers?utm_source=chatgpt.com)

### Important considerations for Nexyra

Assuming this is for **Nexyra Content Creator Pro**, Apple will likely require the most platform-specific engineering work.

- Screen recording through ScreenCaptureKit.
- Microphone and camera authorization.
- Sandboxed local file access.
- Properly signed embedded binaries and helper processes.
- User consent for recording activities.
- Appropriate network permissions for optional cloud services.
- Compliance with Apple's payment policies if you introduce paid cloud publishing and analytics.

Apple requires sandboxing for Mac App Store applications. [Apple Developer](https://developer.apple.com/macos/distribution?utm_source=chatgpt.com)

I would also distribute a separately signed and notarized `.dmg` through GitHub and your website as an alternative.

## 3. Microsoft Store

**Register:** https://storedeveloper.microsoft.com/

**Publishing portal:** https://partner.microsoft.com/dashboard

Microsoft now supports free developer registration for both companies and individuals through its new onboarding process.

### Steps

1. Create a company developer account.
2. Complete business and identity verification.
3. Reserve your application name.
4. Compile your Windows application.
5. Package it using MSIX.
6. Create your application listing in Partner Center.
7. Upload screenshots, descriptions, system requirements and the privacy policy.
8. Upload the MSIX package.
9. Set the price to free.
10. Submit for certification.
11. Publish following approval.

### Why I recommend MSIX

Microsoft provides the following benefits for Store-distributed MSIX applications:

- Free code signing.
- Free binary hosting.
- Automatic updates.
- Trusted installation.
- Clean uninstallation.
- Staged releases and package testing.

Traditional `.exe` and `.msi` installers are also accepted, but you are responsible for obtaining an appropriate code-signing certificate. [Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/publish-first-app?utm_source=chatgpt.com)

## 4. Ubuntu App Center

**Developer portal:** https://snapcraft.io/

**Publishing dashboard:** https://dashboard.snapcraft.io/

**Documentation:** https://snapcraft.io/docs/releasing-your-app/

Ubuntu is probably the easiest starting point, particularly given your existing Linux development environment.

### Steps

1. Create a Snapcraft publisher account.
2. Install Snapcraft.
3. Create a `snapcraft.yaml` packaging configuration.
4. Declare the Apache 2.0 license.
5. Configure the application's required system interfaces.
6. Build and locally test the Snap package.
7. Register the application name.
8. Upload the package.
9. Pass the automated security review and any required manual review.
10. Release the application to the stable channel.

### Example publishing commands

```bash
sudo snap install snapcraft --classic

snapcraft login

snapcraft register nexyra

snapcraft

snapcraft upload --release=stable nexyra_1.0.0_amd64.snap
```

Once published, users can find the application through Ubuntu App Center or install it using:

```bash
sudo snap install nexyra
```

Ubuntu's App Center prioritizes Snap packages. Canonical also provides release channels for development, beta testing and stable production releases. [Snapcraft 9.3 documentation](https://snapcraft.io/docs/releasing-your-app/?utm_source=chatgpt.com)

For a screen-recording application, you will need to configure and test access to the camera, microphone, display server, GPU, multimedia services and filesystem under Snap confinement.

## 5. Additional distribution channels I recommend

You should not limit distribution to the three official stores.

| Distribution channel | Platform | Package |
|---|---|---|
| Mac App Store | macOS | Signed application |
| Microsoft Store | Windows | MSIX |
| Ubuntu App Center | Linux | Snap |
| Flathub | Multiple Linux distributions | Flatpak |
| Homebrew Cask | macOS | DMG |
| WinGet | Windows | MSIX / EXE / MSI |
| GitHub Releases | All platforms | Native installers |
| Nexyra website | All platforms | Native installers |

Flathub is particularly valuable because it reaches Linux users outside Ubuntu.

One consideration given your use of Codex: Flathub currently requires disclosure of AI-generated material and prohibits AI agents from creating or automating submission pull requests. Reviewers may reject submissions based on maintainability or the extent of generated code. [Flathub Documentation](https://docs.flathub.org/docs/for-app-authors/requirements?utm_source=chatgpt.com)

## 6. Automating distribution with GitHub Actions

Since your application is developed in Rust, I would establish a cross-platform CI/CD release pipeline that generates platform-specific builds from a single source repository.

```text
GitHub Repository — Apache 2.0
│
└── Version Tag (v1.0.0)
    │
    ├── Linux Build
    │   ├── Snap
    │   ├── Flatpak
    │   ├── DEB
    │   └── AppImage
    │
    ├── Windows Build
    │   ├── MSIX
    │   └── EXE / MSI
    │
    ├── macOS Build
    │   ├── Signed App Store package
    │   └── Signed and notarized DMG
    │
    └── Release Pipeline
        ├── GitHub Releases
        ├── Microsoft Store
        ├── Apple Mac App Store
        └── Snap Store
```

Maintain one codebase and automate compilation, packaging, signing, artifact generation and supported store uploads. Store certification and approval still apply.

## 7. Common submission materials

Prepare the following once and reuse them across the stores:

- Application name and branding.
- High-resolution application icons.
- Application screenshots.
- Product description.
- Public GitHub repository.
- Apache 2.0 license and third-party dependency notices.
- Privacy policy.
- Technical support URL.
- System requirements.
- Release notes and version history.
- Data collection and permissions disclosures.
- Software bill of materials (SBOM).

## 8. Recommended annual budget

| Expense | Annual cost |
|---|---:|
| Apple Developer Program | $99 |
| Microsoft Store developer account | $0 |
| Snap Store publisher account | $0 |
| Flathub distribution | $0 |
| GitHub public repository | $0 |
| GitHub Actions | Potentially $0 within eligible usage |
| Microsoft Store MSIX code signing | $0 |
| **Minimum annual cost** | **$99** |

## My recommendation for Nexyra

Launch the free, Apache 2.0 desktop application through all three official stores, alongside GitHub Releases and direct downloads from the Nexyra website.

Prioritize distribution in this order:

1. Ubuntu App Center.
2. Microsoft Store.
3. Apple Mac App Store.
4. Flathub.
5. WinGet and Homebrew.

This gives Nexyra broad distribution, automatic software updates, trusted installation, open-source visibility and organic product discovery without significant recurring distribution expenses.

The main uncertainty is whether Nexyra's current recording, multimedia and helper-process architecture will work without modification under Apple's and Ubuntu's sandboxing requirements. I would evaluate those requirements before finalizing the production release pipeline.