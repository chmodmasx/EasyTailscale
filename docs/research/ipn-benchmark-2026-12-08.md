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

## Independent reverse-order replication

Commit 4f0f26e3054da561961afa43561606919ea87853; run [47992598972](https://github.com/chmodmasx/EasyTailscale/actions/runs/47992598972), job 147228182563, artifact 16136954471 (1199964 bytes). All 20 triggered jobs passed; full recovery again passed (147228183148). Cargo dependency cache hit confirmed. All 20 JSON records inspected: four idle records, four close records, twelve transition records. All idle records have 121 samples, 120.0018–120.0029 s, nondecreasing sampled CPU ticks and zero failed reads. Both IPN trials have one watch-ended and one watch-ready. All twelve stop/reconnect rounds completed.

| Trial | Mode | CPU seconds estimate | Median total PSS KiB | Median GUI PSS KiB | Auto reads |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 | IPN | 0.56 | 43399 | 23275 | 7 |
| 2 | polling | 1.47 | 23217 | 23217 | 24 |
| 3 | polling | 1.44 | 23337 | 23337 | 24 |
| 4 | IPN | 0.50 | 42896 | 23456 | 6 |

Mean CPU time 1.455 vs 0.530 s (63.6% lower); one logical core 1.2125% vs 0.4417%. Mean total PSS 22.73 vs 42.14 MiB (+19.40 MiB), GUI PSS 22.73 vs 22.82 MiB. Auto reads 24 vs 6.5 (72.9% lower). Six stop and six reconnect samples per mode: mean stop 2556.71 vs 462.30 ms; reconnect 2931.65 vs 464.19 ms. Combined mean 2744.18 vs 463.25 ms (5.92x). Observed ranges 1600.95–3209.87 vs 457.23–472.82 ms. Close 115.73 vs 115.81 ms. Two runners now reproduce the relative CPU advantage (62.6% and 63.6%) and lower visual latency. Do not pool repeated transitions as independent runner observations or infer production performance. Debug binary, one synthetic peer, same sampled accounting limitations. IPN remains opt-in while robustness gates progress.
