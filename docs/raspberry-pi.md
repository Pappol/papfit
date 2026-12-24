# Set up Papfit on a Raspberry Pi

You need a Raspberry Pi 4 or 5 with 64-bit Raspberry Pi OS, and a [Tailscale](https://tailscale.com)
account with the app installed on your phone and Mac. Run the commands on the Pi unless a step says
otherwise.

## 1. Install Docker and Tailscale

```sh
curl -fsSL https://get.docker.com | sh
sudo usermod -aG docker "$USER"   # then log out and in again
curl -fsSL https://tailscale.com/install.sh | sh
sudo tailscale up
```

Docker must be version 28 or later (`docker --version`). Earlier versions could let other devices on
your home network reach a port that is meant only for the Pi.

## 2. Start Papfit

```sh
git clone https://github.com/Pappol/papfit.git
cd papfit
cp .env.example .env              # check that the user ID matches the output of `id`
mkdir data

# Choose the newest published version. The last line shows it.
version=$(curl -fsSL https://api.github.com/repos/Pappol/papfit/releases/latest \
  | sed -n 's/.*"tag_name": "v\([^"]*\)".*/\1/p')
sed -i "s/^PAPFIT_VERSION=.*/PAPFIT_VERSION=$version/" .env
grep PAPFIT_VERSION .env

docker compose up --detach --wait
curl http://127.0.0.1:8080/api/v1/health
```

A `not found` error means that this version has no image. Set `PAPFIT_VERSION` in `.env` to one from the
[releases page](https://github.com/Pappol/papfit/releases).

While the image is private, Docker first needs a
[personal access token](https://github.com/settings/tokens) with the `read:packages` scope:
`docker login ghcr.io -u YOUR_GITHUB_NAME`.

## 3. Open it through Tailscale

Turn on MagicDNS and HTTPS certificates in the
[Tailscale DNS settings](https://login.tailscale.com/admin/dns). Certificate names are listed publicly,
so give the Pi a name that you don't mind others seeing. Then run:

```sh
sudo tailscale serve --bg 8080
tailscale serve status            # shows the address, such as https://pi.example.ts.net
```

Every device in your Tailscale network can open that address and change your data. Do not use
`tailscale funnel`, which would open it to everyone.

On the iPhone, open the address in Safari, tap **Share**, then **Add to Home Screen**.

For reminders, open Papfit from its new icon, go to **Notifications** at the bottom of the page, tap
**Turn on** and then **Send a test**. The Pi sends notifications through Apple, so they arrive even when
Tailscale is off on the phone. Opening Papfit still needs Tailscale.

## 4. Copy the backups to another device

Papfit makes a backup every day in `data/backups` and keeps the last 14. They are on the same card as
the database, so copy them somewhere else too. On the Mac, first check that this works (replace `pi@pi`
with your own user and Pi name):

```sh
mkdir -p ~/papfit-backups
rsync -a pi@pi:papfit/data/backups/ ~/papfit-backups/
```

It has to run without asking for a password, so [set up an SSH key](https://www.raspberrypi.com/documentation/computers/remote-access.html#configure-ssh-without-a-password)
if it asks. To run it every day, save this as `~/Library/LaunchAgents/papfit.backups.plist`, with your
own user names:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>papfit.backups</string>
  <key>ProgramArguments</key>
  <array>
    <string>/usr/bin/rsync</string>
    <string>-a</string>
    <string>pi@pi:papfit/data/backups/</string>
    <string>/Users/YOU/papfit-backups/</string>
  </array>
  <key>StartCalendarInterval</key>
  <dict><key>Hour</key><integer>12</integer><key>Minute</key><integer>0</integer></dict>
</dict>
</plist>
```

Then run `launchctl load ~/Library/LaunchAgents/papfit.backups.plist`. If the Mac is asleep at noon,
the copy runs when it wakes up.

## 5. Turn on automatic updates

```sh
deploy/install-auto-update.sh
```

Every 10 minutes the Pi looks for a new release. If there is one, it backs up the database, installs the
release and restarts Papfit. If the new version doesn't start, it goes back to the previous version and
restores that backup, and then waits for the next release.

If the power goes out during an update, the next check finishes it or goes back.

The Pi asks GitHub, so nothing on the Pi is opened to the internet. It also means that whoever can merge
to `main` on GitHub decides what runs on your Pi, so protect your GitHub account with two-factor
authentication.

```sh
journalctl -u papfit-update                     # see past updates
sudo systemctl start papfit-update              # look for a release now
sudo systemctl disable --now papfit-update.timer  # turn automatic updates off
```

To install a certain version by hand, for example one that failed before:

```sh
git pull
deploy/update.sh 0.4.0
```

With automatic updates on, going back to an older version lasts only until the next check. Turn them off
first.

## Restore a backup

```sh
docker compose down
ls data/backups
docker compose run --rm papfit restore /data/backups/FILE
docker compose up --detach --wait
```

The database that you replace is kept in `data`, with `before-restore` in its name. Try this once before
you rely on it.

If `data/papfit.db` is missing when Papfit starts, it restores the newest backup by itself. To start over
with no data, move `data/backups` away as well.
