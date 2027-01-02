package refuse

const Mode = "refused by the system"

const Report = Mode + ` exit status 2
  runtime: failed to create new OS thread
  runtime: may need to increase max user processes (ulimit -u)
  fatal error: newosproc
`
