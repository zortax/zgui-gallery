"""Fetch a page of releases and print the newest ones."""

import asyncio
import json
from dataclasses import dataclass
from urllib.request import urlopen

API = "https://api.github.com/repos/{owner}/{repo}/releases"


@dataclass(frozen=True)
class Release:
    tag: str
    name: str
    draft: bool = False

    @property
    def label(self) -> str:
        return f"{self.tag:<12} {self.name}"


async def releases(owner: str, repo: str, limit: int = 5) -> list[Release]:
    url = API.format(owner=owner, repo=repo)
    body = await asyncio.to_thread(lambda: urlopen(url, timeout=10).read())
    items = json.loads(body)
    return [
        Release(item["tag_name"], item["name"] or "untitled", item["draft"])
        for item in items[:limit]
        if not item["draft"]
    ]


if __name__ == "__main__":
    for release in asyncio.run(releases("zortax", "zgui")):
        print(release.label)
