# Publishing Guide

## Prerequisites

1. A GitHub account with a repo for this project
2. A [crates.io](https://crates.io) account linked to your GitHub
3. Rust toolchain installed locally (`rustup`)

## Step 1: Prepare the Repository

```bash
# Update Cargo.toml with your actual GitHub repo URL
# Replace "semdiff/semdiff" with your "username/semdiff"

cd semdiff
git init
git add .
git commit -m "Initial release: semdiff v0.1.0"
git remote add origin git@github.com:YOUR_USERNAME/semdiff.git
git push -u origin main
```

## Step 2: Publish to crates.io

```bash
# Login to crates.io (one-time)
cargo login

# Dry run to verify everything is correct
cargo publish --dry-run

# Publish!
cargo publish
```

After this, anyone can install with:
```bash
cargo install semdiff
```

## Step 3: Create a GitHub Release (triggers cross-platform builds)

```bash
# Tag the release
git tag v0.1.0
git push origin v0.1.0
```

The `.github/workflows/release.yml` workflow will automatically:
- Build binaries for Linux (x86_64, aarch64), macOS (Intel, Apple Silicon), and Windows
- Create a GitHub Release with all binaries and SHA256 checksums
- Publish to crates.io (requires `CARGO_REGISTRY_TOKEN` secret in repo settings)

### Setting up the crates.io secret

1. Go to https://crates.io/settings/tokens and create an API token
2. In your GitHub repo: Settings → Secrets → Actions → New repository secret
3. Name: `CARGO_REGISTRY_TOKEN`, Value: your token

## Step 4: Set Up Homebrew Tap

```bash
# Create a new repo: github.com/YOUR_USERNAME/homebrew-tap
# Add the formula file:

mkdir -p Formula
cp homebrew/semdiff.rb Formula/semdiff.rb

# Update the formula with:
# 1. Your actual GitHub username in all URLs
# 2. The SHA256 checksums from the GitHub Release checksums-sha256.txt
# Commit and push to the homebrew-tap repo
```

Users install with:
```bash
brew tap YOUR_USERNAME/tap
brew install semdiff
```

## Step 5: Update for New Releases

1. Bump `version` in `Cargo.toml`
2. Update the version in `homebrew/semdiff.rb`
3. Commit, tag, and push:
   ```bash
   git add -A
   git commit -m "Release v0.2.0"
   git tag v0.2.0
   git push && git push origin v0.2.0
   ```
4. After the release workflow completes, update SHA256 hashes in the Homebrew formula
