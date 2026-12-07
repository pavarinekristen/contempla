# shellcheck shell=bash
# Carregue com `source scripts/env.sh` antes de usar o ctg ou o stellar neste projeto.
# As identidades Stellar do Contempla (admin, ana, bruno, carla, davi, loja e golpe)
# ficam num diretório de configuração próprio, separadas das de outros projetos da
# máquina. Para outro diretório, defina CONTEMPLA_CONFIG_HOME antes.
export XDG_CONFIG_HOME="${CONTEMPLA_CONFIG_HOME:-$HOME/.contempla-config}"
