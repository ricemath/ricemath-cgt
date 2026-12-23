"""Check the release tag and public Maven coordinate before any publication."""
import os
import tomllib
import urllib.error
import urllib.request

from pathlib import Path

version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
if os.environ["GITHUB_REF_NAME"] != f"v{version}":
    message = f"Tag must be v{version}"
    raise SystemExit(message)
url = f"https://repo.maven.apache.org/maven2/com/ricemath/ricemath-cgt/{version}/ricemath-cgt-{version}.pom"
try:
    with urllib.request.urlopen(url, timeout=30):
        exists = True
except urllib.error.HTTPError as error:
    if error.code != 404:
        message = f"Maven Central version check failed: HTTP {error.code}"
        raise SystemExit(message) from error
    exists = False
except urllib.error.URLError as error:
    message = f"Maven Central version check failed: {error.reason}"
    raise SystemExit(message) from error
with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
    output.write(f"exists={str(exists).lower()}\n")
if exists:
    print(f"Version {version} already exists on Maven Central; publication skipped")
