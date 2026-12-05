const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const {measure, hardware} = require('./profile-runner.cjs');
function folder(t) {
    const base = path.resolve('target');
    const directory = path.join(base, `profiler-test-${crypto.randomUUID()}`);
    t.after(() => {
        assert.equal(path.dirname(directory), base);
        assert.ok(path.basename(directory).startsWith('profiler-test-'));
        assert.ok(!fs.lstatSync(directory).isSymbolicLink());
        fs.rmSync(directory, {recursive: true});
    });
    return directory;
}
test('measurement preserves split phase markers, output, exit code and system sample', async t => {
    const directory = folder(t);
    const script = "process.stdout.write('NORYX_PHA'); setTimeout(() => {process.stdout.write('SE clippy\\n'); process.stdout.write('NORYX_PHASE release\\n');}, 30);";
    const report = await measure(process.execPath, ['-e', script], directory, 'synthetic');
    assert.equal(report.exitCode, 0);
    assert.ok(report.seconds > 0);
    assert.deepEqual(report.phases.map(p => p.name), ['preparation', 'clippy', 'release']);
    assert.ok(fs.readFileSync(path.join(directory, 'build.log'), 'utf8').includes('NORYX_PHASE release'));
    assert.ok(fs.readFileSync(path.join(directory, 'samples.jsonl'), 'utf8').length > 0);
    assert.equal(JSON.parse(fs.readFileSync(path.join(directory, 'summary.json'))).exitCode, 0);
    assert.ok(hardware().memoryGiB > 0);
});
test('failed builds retain diagnostics and fail the measurement', async t => {
    const directory = folder(t);
    await assert.rejects(measure(process.execPath, ['-e', "console.error('failure evidence'); process.exitCode = 7;"], directory, 'failure'), /7/);
    assert.equal(JSON.parse(fs.readFileSync(path.join(directory, 'summary.json'))).exitCode, 7);
    assert.ok(fs.readFileSync(path.join(directory, 'build.log'), 'utf8').includes('failure evidence'));
});
