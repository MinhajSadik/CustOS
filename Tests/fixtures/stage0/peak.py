import os
from pathlib import Path
from statistics import median

root = Path.cwd()
for walker in ("walk-swift", "walk-go"):
    peaks = []
    for run in range(5):
        child = os.posix_spawn(
            str(root / walker),
            [walker, str(root / "tree")],
            os.environ,
            file_actions=[(os.POSIX_SPAWN_OPEN, 1, os.devnull, os.O_WRONLY, 0)],
        )
        _, status, usage = os.wait4(child, 0)
        assert os.waitstatus_to_exitcode(status) == 0
        peaks.append(usage.ru_maxrss)
    print(walker, "Darwin peak RSS bytes", peaks, "median", median(peaks))
