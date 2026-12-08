# IPN benchmark — first measured baseline (2026-12-08 UTC)

Source commit 25cf695f6b11a05d33e540050583e6ccd9e49287; [run 47987387559](https://github.com/chmodmasx/EasyTailscale/actions/runs/47987387559), job 147211046180, artifact 16134924735 (529199 bytes, 21 files, seven-day retention). All 24 triggered jobs passed, including recovery job 147211046676. The artifact was downloaded and all eight JSON records inspected. Each idle trial had 121 samples over 120.0007–120.0017 seconds, no negative adjacent CPU tick deltas and no failed status reads. Both IPN trials had one watch-ended and one watch-ready during the idle window.

| Trial | Mode | CPU seconds estimate | Median total PSS KiB | Median GUI PSS KiB | Auto reads | Stop request to frame ms | Reconnect request to frame ms | Close ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | polling | 0.97 | 23385 | 23385 | 24 | 2668.346 | 3009.789 | 109.801 |
| 2 | IPN | 0.38 | 43036 | 23368 | 6 | 345.037 | 339.682 | 211.818 |
| 3 | IPN | 0.36 | 42775 | 23007 | 6 | 346.604 | 346.958 | 212.656 |
| 4 | polling | 1.01 | 23371 | 23371 | 24 | 2751.977 | 2916.049 | 110.866 |

Mean CPU time 0.99 vs 0.37 seconds (62.6% lower). Mean total median PSS 22.83 vs 41.90 MiB (19.07 MiB extra), GUI PSS about 22.8 vs 22.6 MiB. Mean automatic reads 24 vs 6 (75% lower). Mean request-to-sampled-frame across both transitions 2836.54 vs 344.57 ms (~8.23x). Mean close ~110 vs ~212 ms. These are descriptive results from two trials per mode on one runner, not independent statistical observations or exact process accounting. The polling phase may bias latency; debug binary, synthetic peer, software renderer. Total daemon/compositor CPU and precise CLI launches/wakeups not measured. No assertion about real users or different releases.

Decision: IPN merits continued evaluation. Keep opt-in until independent reverse-order replication, absent-at-startup and repeated restart tests, version mismatch behavior, and full Linux/TUN validation. No silent default or release change.
