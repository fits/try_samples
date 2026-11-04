import { readFile } from 'fs/promises'
import { Octokit } from 'octokit'

const token = process.env.GITHUB_TOKEN
const config = JSON.parse(await readFile(process.argv[2]))

for (const prop of ['owner', 'repo', 'manifest']) {
    if (!Object.hasOwn(config, prop)) {
        console.error(`invalid config file. not found "${prop}"`)
        process.exit(1)
    }
}

const octokit = new Octokit({ auth: token })

const owner = config.owner
const repo = config.repo

const alerts = await octokit.rest.dependabot.listAlertsForRepo({
    owner,
    repo,
    state: 'open',
    manifest: config.manifest.join(','),
})

for (const d of alerts.data) {
    const res = await octokit.rest.dependabot.updateAlert({
        owner,
        repo,
        alert_number: d.number,
        state: 'dismissed',
        dismissed_reason: 'not_used',
        dismissed_comment: 'updated by script',
    })

    console.log(`updated: alert_number=${res.data.number}, state=${res.data.state}`)
}
