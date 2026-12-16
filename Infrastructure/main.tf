
provider "helm" {
  kubernetes = {
    # TODO: Cluster connection details
    # TODO: Authentication
  }
}

resource "helm_release" "agones" {
  name       = "agones"
  repository = "https://agones.dev/chart/stable"
  chart      = "agones"
  version    = "1.47.0"

  namespace        = "agones-system"
  create_namespace = true

  timeout = 600
  wait    = true
}

resource "helm_release" "open_match" {
  name       = "open-match"
  repository = "https://open-match.dev/chart/stable"
  chart      = "open-match"
  version    = "1.8.1"

  namespace        = "open-match"
  create_namespace = true

  timeout = 600
  wait    = true
}
