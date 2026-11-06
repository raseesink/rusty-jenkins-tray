// Real plugin model objects, seeded without remote SCM scanning or checkout.
import jenkins.model.Jenkins
import groovy.json.JsonSlurper
import com.cloudbees.hudson.plugins.folder.Folder
import jenkins.branch.OrganizationFolder
import jenkins.branch.Branch
import jenkins.scm.api.SCMHead
import hudson.scm.NullSCM
import hudson.model.FreeStyleProject
import org.jenkinsci.plugins.workflow.multibranch.WorkflowMultiBranchProject

def j = Jenkins.get()
def manifest = new JsonSlurper().parse(new File(j.rootDir, 'rjt-plugin-pin.json'))
manifest.plugins.each { pin ->
    def plugin = j.pluginManager.getPlugin(pin.id)
    assert plugin != null && plugin.active && plugin.version == pin.version
}
def root = j.createProject(Folder, 'rjt-plugin-root')
['left', 'right'].each { name ->
    def folder = root.createProject(Folder, name)
    folder.createProject(FreeStyleProject, 'same').save()
    folder.save()
}
root.createProject(Folder, 'empty-folder').save()
def emptyMulti = root.createProject(WorkflowMultiBranchProject, 'empty-multi')
emptyMulti.setDisabled(true)
emptyMulti.save()
def organization = root.createProject(OrganizationFolder, 'org')
organization.setDisabled(true)
def repository = new WorkflowMultiBranchProject(organization, 'repo')
repository.onCreatedFromScratch()
repository.setDisabled(true)
organization.addLoadedChild(repository, 'repo')
def factory = repository.getProjectFactory()
factory.setOwner(repository)
['main', 'feature/one', 'literal%2Fone', 'rélease + 1'].each { raw ->
    def branch = new Branch('owned-fixture-source', new SCMHead(raw), new NullSCM(), [])
    def job = factory.newInstance(branch)
    job.setDisplayName(raw)
    repository.addLoadedChild(job, job.name)
    job.save()
}
repository.save()
organization.save()
root.save()
