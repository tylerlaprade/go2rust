.[0] as $run | .[1] as $jobs |
$run.html_url == $url and $run.path == ".github/workflows/gate.yml" and
$run.head_branch == "master" and $run.head_sha == $base and
$run.event == "workflow_dispatch" and $run.display_title == ("Gate " + $candidate) and
$run.status == "completed" and $run.conclusion == "success" and
$jobs.total_count == ($jobs.jobs | length) and
all($jobs.jobs[]; .run_id == $run.id and .conclusion == "success") and
([$jobs.jobs[].name] | sort) == (["plan", "verdict", ($parts[] | "check (\(.))")] | sort)
