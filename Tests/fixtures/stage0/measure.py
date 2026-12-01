import os
from pathlib import Path
from statistics import median
import stat
import subprocess
from time import perf_counter_ns

root = Path.cwd()
assert root.parent.resolve() == Path("/private/tmp") and root.name.startswith("custos-discovery.")
tree = root / "tree"
tree.mkdir()
for directory in range(20):
    group = tree / str(directory)
    group.mkdir()
    for number in range(256):
        (group / str(number)).touch(exist_ok=False)

walkers = ("walk-swift", "walk-go")

def sample(walker):
    start = perf_counter_ns()
    output = subprocess.check_output([root / walker, tree], text=True).strip()
    elapsed = (perf_counter_ns() - start) / 1_000_000
    assert output == "5120 0", output
    return round(elapsed, 2)

times = {walker: [] for walker in walkers}
for walker in walkers:
    sample(walker)
for index in range(10):
    for walker in (walkers if index % 2 == 0 else walkers[::-1]):
        times[walker].append(sample(walker))
for walker in walkers:
    print(walker, times[walker], "median ms", round(median(times[walker]), 2))

cases = root / "accounting"
cases.mkdir()
dense = cases / "dense"
with dense.open("xb") as stream:
    stream.write(b"x" * 16384)
os.link(dense, cases / "alias")
with (cases / "sparse").open("xb") as stream:
    stream.truncate(8 * 1024 * 1024)
(cases / "link").symlink_to("dense")
entries = [path.lstat() for path in cases.iterdir()]
regular = [entry for entry in entries if stat.S_ISREG(entry.st_mode)]
unique = {(entry.st_dev, entry.st_ino): entry for entry in regular}
links = sum(stat.S_ISLNK(entry.st_mode) for entry in entries)
assert (len(regular), len(unique), links) == (3, 2, 1)
print("regular names / unique / symlinks", len(regular), len(unique), links)
print(
    "logical by name / unique / allocated unique",
    sum(entry.st_size for entry in regular),
    sum(entry.st_size for entry in unique.values()),
    sum(entry.st_blocks * 512 for entry in unique.values()),
)
