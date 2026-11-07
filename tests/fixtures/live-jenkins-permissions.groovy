// Scoped roles and fixed controls, only in the newly owned loopback fixture.
import jenkins.model.Jenkins
import hudson.model.Item
import hudson.security.ACL
import hudson.security.ProjectMatrixAuthorizationStrategy
import hudson.security.AuthorizationMatrixProperty
import jenkins.security.ApiTokenProperty
import jenkins.util.Timer
import org.jenkinsci.plugins.matrixauth.AuthorizationType
import org.jenkinsci.plugins.matrixauth.PermissionEntry
import org.jenkinsci.plugins.matrixauth.inheritance.InheritParentStrategy
import java.util.concurrent.TimeUnit

def j = Jenkins.get()
def reader = new PermissionEntry(AuthorizationType.USER, 'rjt-reader')
def builder = new PermissionEntry(AuthorizationType.USER, 'rjt-builder')
['reader', 'builder'].each { role ->
    def user = j.securityRealm.createAccount('rjt-' + role, 'disposable-scoped-fixture-password')
    def token = user.getProperty(ApiTokenProperty).tokenStore.generateNewToken('scoped-acceptance')
    user.save()
    new File(j.rootDir, 'rjt-' + role + '-token').setText(token.plainValue, 'UTF-8')
}
def strategy = new ProjectMatrixAuthorizationStrategy()
strategy.add(Jenkins.ADMINISTER, new PermissionEntry(AuthorizationType.USER, 'rjt-fixture'))
strategy.add(Jenkins.READ, reader)
strategy.add(Jenkins.READ, builder)
j.setAuthorizationStrategy(strategy)
def applySuccessGrants = { boolean readable ->
    def grants = [(Item.DISCOVER): ([reader, builder] as Set), (Item.READ): ([builder] as Set), (Item.BUILD): ([builder] as Set)]
    if (readable) { grants[Item.READ].add(reader) }
    def project = j.getItemByFullName('rjt-success')
    project.removeProperty(AuthorizationMatrixProperty.class)
    project.addProperty(new AuthorizationMatrixProperty(grants, new InheritParentStrategy()))
    project.save()
}
applySuccessGrants(true)
def queued = j.getItemByFullName('rjt-queued')
queued.addProperty(new AuthorizationMatrixProperty([(Item.READ): ([reader] as Set)], new InheritParentStrategy()))
queued.save()
j.save()
// Only these fixed operation names affect this one fixed job. No script input.
Runnable control = {
    def failed = new File(j.rootDir, 'rjt-permission-control-failed')
    def request = new File(j.rootDir, 'rjt-permission-request')
    if (!request.isFile() || failed.exists()) { return }
    def context = ACL.as2(ACL.SYSTEM2)
    try {
        def operation = request.getText('UTF-8')
        assert operation == 'revoke' || operation == 'restore'
        applySuccessGrants(operation == 'restore')
        assert request.delete()
        new File(j.rootDir, 'rjt-permission-ack').setText(operation, 'UTF-8')
    } catch (Throwable problem) {
        failed.setText(problem.class.name, 'UTF-8')
    } finally {
        context.close()
    }
} as Runnable
Timer.get().scheduleWithFixedDelay(control, 0, 100, TimeUnit.MILLISECONDS)
