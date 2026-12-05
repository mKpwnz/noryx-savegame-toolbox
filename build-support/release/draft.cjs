const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const {versionFromCargo, releasePullRequest, checkTag} = require('./metadata.cjs');

const FILES = Object.freeze({
    windows: 'noryx-uptime-tools.exe',
    linux: 'noryx-uptime-tools-linux-x64.AppImage',
    macos_arm64: 'noryx-uptime-tools-macos-arm64.dmg',
    macos_x64: 'noryx-uptime-tools-macos-x64.dmg',
});
const MAC_NOTICE = '> **EXPERIMENTAL: macOS Apple Silicon (ARM64) and Intel (x64).** Both require macOS 14+ and a Metal GPU. Not notarized; native GUI/game integration remains unverified. Manual updates only.';

function renderNotes(body, version, repo) {
    if (!body?.trim() || body.length > 65536) throw new Error('Release description is empty or too large.');
    const values = {version, tag: `v${version}`};
    for (const [platform, file] of Object.entries(FILES)) {
        values[`${platform}_file`] = file;
        values[`${platform}_url`] = `https://github.com/${repo.owner}/${repo.repo}/releases/download/v${version}/${file}`;
    }
    let notes = body.trim().replace(/\{\{([a-z][a-z0-9_]*)\}\}/g, (_, key) => {
        if (!Object.hasOwn(values, key)) throw new Error(`Unknown release placeholder: {{${key}}}`);
        return values[key];
    });
    for (const arch of ['arm64', 'x64']) {
        notes = notes.replaceAll(`noryx-uptime-tools-macos-${arch}.zip`, FILES[`macos_${arch}`]);
    }
    if (!notes.includes(MAC_NOTICE)) notes += `\n\n${MAC_NOTICE}`;
    return notes;
}

function readAssets(directory) {
    const names = Object.values(FILES);
    const entries = fs.readdirSync(directory, {withFileTypes: true});
    if (entries.length !== names.length || entries.some(e => !e.isFile() || !names.includes(e.name))) {
        throw new Error('Expected exactly the four Tools files from this workflow run; no Lab or extra entries.');
    }
    return names.map(name => {
        const filename = path.join(directory, name);
        const stat = fs.lstatSync(filename);
        if (!stat.isFile() || stat.size < 512 || stat.size > 256 * 1024 * 1024) throw new Error(`Invalid artifact: ${name}`);
        const data = fs.readFileSync(filename);
        const dmg = name.endsWith('.dmg');
        const valid = dmg ? data.subarray(-512, -508).toString() === 'koly' :
            name.endsWith('.exe') ? data.subarray(0, 2).toString() === 'MZ' :
                data.subarray(0, 4).equals(Buffer.from([0x7f, 0x45, 0x4c, 0x46]));
        if (!valid) throw new Error(`Unexpected artifact format: ${name}`);
        return {name, data, size: stat.size, digest: `sha256:${crypto.createHash('sha256').update(data).digest('hex')}`};
    });
}

async function findRelease(github, repo, tag) {
    const matches = [];
    for (let page = 1; page <= 4; page++) {
        const releases = (await github.rest.repos.listReleases({...repo, per_page: 100, page})).data;
        matches.push(...releases.filter(release => release.tag_name === tag));
        if (matches.length > 1) throw new Error('Multiple release candidates use this version.');
        if (releases.length < 100) return matches[0] ?? null;
    }
    throw new Error('Release history exceeds the bounded lookup; refusing an ambiguous new draft.');
}

function assertOwnedDraft(release, sha, marker) {
    if (!release.draft) throw new Error('Release is already published; it will not be modified.');
    if (release.target_commitish !== sha || !release.body?.includes(marker)) {
        throw new Error('Existing draft belongs to another/manual candidate; it will not be overwritten.');
    }
}

async function uploadAssets(github, repo, release, assets, sha, marker) {
    const existing = (await github.rest.repos.listReleaseAssets({...repo, release_id: release.id, per_page: 100})).data;
    if (existing.length > 4 || existing.some(a => !Object.values(FILES).includes(a.name))) {
        throw new Error('Unexpected assets in draft; refusing to overwrite them.');
    }
    for (const asset of assets) {
        const current = (await github.rest.repos.getRelease({...repo, release_id: release.id})).data;
        assertOwnedDraft(current, sha, marker);
        const prior = existing.find(a => a.name === asset.name);
        if (prior) {
            if (prior.state !== 'uploaded' || prior.digest !== asset.digest) throw new Error(`Draft asset mismatch: ${asset.name}`);
            continue;
        }
        const label = asset.name.includes('macos-arm64') ? 'macOS Apple Silicon ARM64 (EXPERIMENTAL)' :
            asset.name.includes('macos-x64') ? 'macOS Intel x64 (EXPERIMENTAL)' : asset.name;
        const uploaded = (await github.rest.repos.uploadReleaseAsset({
            ...repo, release_id: release.id, name: asset.name, label, data: asset.data,
            headers: {'content-type': asset.name.endsWith('.dmg') ? 'application/x-apple-diskimage' : 'application/octet-stream', 'content-length': asset.size},
        })).data;
        if (uploaded.digest !== asset.digest) throw new Error(`Uploaded digest differs: ${asset.name}`);
    }
}

async function createDraft({github, context, core, directory = 'target/release-artifacts', prNumber}) {
    if (context.ref !== 'refs/heads/release') throw new Error('Only the release branch may create drafts.');
    const version = versionFromCargo(fs.readFileSync('Cargo.toml', 'utf8'));
    const pr = (await github.rest.pulls.get({...context.repo, pull_number: Number(prNumber)})).data;
    releasePullRequest([pr], context.sha);
    const notes = renderNotes(pr.body, version, context.repo);
    const assets = readAssets(directory);
    await checkTag(github, context.repo, `v${version}`, context.sha);
    const marker = `<!-- noryx-release-source:${context.sha} -->`;
    const ready = `<!-- noryx-release-ready:${context.sha} -->`;
    const title = `NORYX | Uptime Tools v${version}`;
    let release = await findRelease(github, context.repo, `v${version}`);
    if (release) assertOwnedDraft(release, context.sha, marker);
    else release = (await github.rest.repos.createRelease({
        ...context.repo, tag_name: `v${version}`, target_commitish: context.sha,
        name: `[UPLOADING] ${title}`, body: `${marker}\nPackages are uploading. Do not publish yet.`, draft: true, prerelease: false,
    })).data;
    await uploadAssets(github, context.repo, release, assets, context.sha, marker);
    const current = (await github.rest.repos.getRelease({...context.repo, release_id: release.id})).data;
    assertOwnedDraft(current, context.sha, marker);
    if (!current.body.includes(ready)) {
        release = (await github.rest.repos.updateRelease({
            ...context.repo, release_id: release.id, name: title,
            body: `${notes}\n\n${marker}\n${ready}`, draft: true,
        })).data;
    }
    await core.summary.addHeading('Release draft ready').addLink(title, release.html_url).write();
}

module.exports = {FILES, MAC_NOTICE, renderNotes, readAssets, assertOwnedDraft, createDraft};
