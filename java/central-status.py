"""Check the release tag and public Maven coordinate before any publication."""
import os
from pathlib import Path
import tomllib
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET

version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
pom = ET.parse("java/pom.xml")
if pom.findtext("{http://maven.apache.org/POM/4.0.0}version") != version:
    raise SystemExit("Cargo and Maven versions differ")
if os.environ["GITHUB_REF_NAME"] != f"v{version}":
    raise SystemExit(f"Tag must be v{version}")
url = f"https://repo.maven.apache.org/maven2/com/ricemath/ricemath-cgt/{version}/ricemath-cgt-{version}.pom"
try:
    with urllib.request.urlopen(url, timeout=30):
        exists = True
except urllib.error.HTTPError as error:
    if error.code != 404:
        raise SystemExit(f"Maven Central version check failed: HTTP {error.code}") from error
    exists = False
except urllib.error.URLError as error:
    raise SystemExit(f"Maven Central version check failed: {error.reason}") from error
with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
    output.write(f"exists={str(exists).lower()}\n")
if exists:
    print(f"Version {version} already exists on Maven Central; publication skipped")
