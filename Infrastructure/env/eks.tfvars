# EKS: a separate kubeconfig so it doesn't clobber the k3s context.
#
#   aws eks update-kubeconfig --name scizor --region us-east-1 \
#     --kubeconfig ~/.kube/scizor-eks.config
kubeconfig_path = "~/.kube/scizor-eks.config"
