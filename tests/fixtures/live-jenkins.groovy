// Only loaded in the acceptance test's newly owned, loopback controller home.
import jenkins.model.Jenkins
import hudson.model.FreeStyleProject
import hudson.model.ParametersDefinitionProperty
import hudson.model.StringParameterDefinition
import hudson.security.AuthorizationStrategy
import hudson.security.HudsonPrivateSecurityRealm
import hudson.security.csrf.DefaultCrumbIssuer
import hudson.tasks.Shell
import hudson.tasks.BatchFile
import jenkins.security.ApiTokenProperty

try {
Jenkins j = Jenkins.get()
j.setNumExecutors(1)
j.setSlaveAgentPort(-1)
j.getUpdateCenter().getSites().clear()
def realm = new HudsonPrivateSecurityRealm(false, false, null)
def user = realm.createAccount('rjt-fixture', 'disposable-fixture-password-not-used')
j.setSecurityRealm(realm)
// Deliberately permissive only inside the test's isolated loopback listener.
j.setAuthorizationStrategy(AuthorizationStrategy.UNSECURED)
j.setCrumbIssuer(new DefaultCrumbIssuer())
def token = user.getProperty(ApiTokenProperty).tokenStore.generateNewToken('acceptance')
user.save()
def nonce = System.getenv('RJT_FIXTURE_NONCE')
assert nonce != null && nonce.size() > 10
boolean windows = hudson.Functions.isWindows()
['success', 'failure', 'running', 'queued'].each { kind ->
    def job = j.createProject(FreeStyleProject, 'rjt-' + kind)
    job.setDisplayName(kind + ' ' + nonce)
    String command
    if (kind == 'running') {
        command = windows ? '@echo fixture-running\r\nping -n 121 127.0.0.1 >NUL\r\n' : 'echo $$ > rjt-owned-shell.pid\necho fixture-running\nsleep 120\n'
    } else {
        command = windows ? '@echo fixture\r\nexit /b ' + (kind == 'failure' ? '1' : '0') + '\r\n' : 'echo fixture\nexit ' + (kind == 'failure' ? '1' : '0') + '\n'
    }
    job.buildersList.add(windows ? new BatchFile(command) : new Shell(command))
    if (kind == 'queued') { job.setAssignedLabel(j.getLabel('rjt-intentionally-absent-node')) }
    job.save()
}
if (!new File(j.rootDir, 'rjt-plugin-pin.json').isFile()) {
    def job = j.createProject(FreeStyleProject, 'rjt-parameter fixture')
    job.addProperty(new ParametersDefinitionProperty(
        new StringParameterDefinition('RJT_FORM_VALUE', 'rjt-default', 'Disposable fixture parameter')))
    // Keep an unintended scheduling attempt observable in the queue.
    job.setAssignedLabel(j.getLabel('rjt-intentionally-absent-node'))
}
j.save()
if (new File(j.rootDir, 'rjt-plugin-pin.json').isFile()) {
    evaluate(new File(j.rootDir, 'rjt-plugin-fixture.groovy'))
}
if (new File(j.rootDir, 'rjt-permission-fixture.groovy').isFile()) {
    evaluate(new File(j.rootDir, 'rjt-permission-fixture.groovy'))
}
// Token never goes to stdout or committed evidence. Parent deletes this home.
new File(j.rootDir, 'rjt-token').setText(token.plainValue, 'UTF-8')

} catch (Throwable problem) {
    new File(Jenkins.get().rootDir, "rjt-bootstrap-failed").text = problem.class.name
    throw problem
}
