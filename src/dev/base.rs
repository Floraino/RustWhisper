/// Um elemento de interface: nome técnico, como costuma ser falado e o que pedir sobre ele.
pub(super) struct Item {
    pub term: &'static str,
    pub spoken: &'static [&'static str],
    pub ideas: &'static [&'static str],
}

const fn item(
    term: &'static str,
    spoken: &'static [&'static str],
    ideas: &'static [&'static str],
) -> Item {
    Item {
        term,
        spoken,
        ideas,
    }
}

// As falas ficam sem acento e em minúsculas, como o texto comparado.
pub(super) const ITEMS: &[Item] = &[
    item(
        "modal",
        &[
            "modal",
            "janelinha que abre por cima",
            "janela que abre por cima",
            "janelinha por cima",
            "janela por cima",
            "caixinha que abre no meio",
            "janelinha no meio da tela",
            "janelinha que aparece no meio",
        ],
        &[
            "Fechar o modal com Esc, com clique fora e com botão visível",
            "Manter o foco do teclado dentro do modal e devolvê-lo ao fechar",
        ],
    ),
    item(
        "toast",
        &[
            "toast",
            "aviso que some sozinho",
            "mensagem que some sozinha",
            "avisinho que some",
            "aviso que aparece e some",
            "notificacao que some",
            "mensagenzinha que some",
        ],
        &[
            "Diferenciar sucesso, erro e informação no toast, sem depender só da cor",
            "Pausar o tempo do toast ao passar o mouse",
        ],
    ),
    item(
        "tooltip",
        &[
            "tooltip",
            "dica quando passa o mouse",
            "textinho quando passa o mouse",
            "balaozinho quando passa o mouse",
            "explicacao quando passa o mouse",
        ],
        &["Mostrar o tooltip também pelo foco do teclado"],
    ),
    item(
        "dropdown",
        &[
            "dropdown",
            "listinha que abre",
            "lista que abre pra baixo",
            "lista que abre para baixo",
            "caixinha de escolher",
            "menu que abre pra baixo",
            "menu que abre para baixo",
        ],
        &["Permitir navegar no dropdown com setas, Enter e Esc"],
    ),
    item(
        "sidebar",
        &[
            "sidebar",
            "menu do lado",
            "menu lateral",
            "barra do lado",
            "barra lateral",
            "menu da esquerda",
        ],
        &[
            "Recolher a sidebar em telas pequenas",
            "Destacar na sidebar a página atual",
        ],
    ),
    item(
        "navbar",
        &[
            "navbar",
            "menu de cima",
            "barra de cima",
            "menu do topo",
            "barra do topo",
        ],
        &["Manter a navbar acessível ao rolar a página"],
    ),
    item(
        "menu hambúrguer",
        &[
            "menu hamburguer",
            "tres risquinhos",
            "tres tracinhos",
            "botao dos risquinhos",
        ],
        &["Dar nome acessível ao botão do menu e fechar com Esc"],
    ),
    item(
        "drawer",
        &[
            "drawer",
            "painel que desliza",
            "gaveta",
            "painel que abre do lado",
            "aba que desliza do lado",
        ],
        &["Animar a entrada do drawer e fechar com Esc ou clique fora"],
    ),
    item(
        "tabs",
        &["tabs", "abinhas", "abas"],
        &["Indicar claramente a aba ativa e permitir trocar pelas setas"],
    ),
    item(
        "accordion",
        &[
            "accordion",
            "sanfona",
            "pergunta que abre e fecha",
            "parte que abre e fecha",
            "coisa que expande",
        ],
        &["Mostrar no accordion se cada item está aberto ou fechado"],
    ),
    item(
        "carrossel",
        &[
            "carrossel",
            "carousel",
            "fotos que passam",
            "imagens que passam",
            "banner que passa",
        ],
        &["Dar controles de anterior, próximo e pausa ao carrossel"],
    ),
    item(
        "card",
        &[
            "card",
            "cards",
            "cartaozinho",
            "quadradinho com informacao",
            "caixinha com informacao",
            "bloquinho",
        ],
        &["Padronizar altura, espaçamento interno e hierarquia dos cards"],
    ),
    item(
        "grid",
        &["grid", "grade", "em quadradinhos", "um do lado do outro"],
        &["Ajustar o número de colunas do grid por tamanho de tela"],
    ),
    item(
        "hero section",
        &[
            "hero",
            "hero section",
            "primeira parte do site",
            "parte de cima do site",
            "comeco da pagina",
        ],
        &["Deixar um único botão principal na hero section"],
    ),
    item(
        "botão de ação principal (CTA)",
        &[
            "cta",
            "botao principal",
            "botao de comprar",
            "botao de acao",
        ],
        &["Destacar o CTA com contraste e texto que diga o resultado da ação"],
    ),
    item(
        "botão flutuante (FAB)",
        &[
            "fab",
            "botao flutuante",
            "botao que fica no canto",
            "bolinha no canto",
        ],
        &["Garantir que o botão flutuante não cubra conteúdo"],
    ),
    item(
        "toggle",
        &[
            "toggle",
            "botaozinho de ligar e desligar",
            "botao de ligar e desligar",
            "chavinha",
            "liga e desliga",
        ],
        &["Mostrar o estado do toggle também por texto ou ícone"],
    ),
    item(
        "checkbox",
        &["checkbox", "quadradinho de marcar", "caixinha de marcar"],
        &["Tornar o texto do checkbox clicável"],
    ),
    item(
        "radio button",
        &[
            "radio button",
            "bolinha de escolher",
            "escolher so uma opcao",
        ],
        &["Mostrar todas as opções e deixar clara a selecionada"],
    ),
    item(
        "slider",
        &["slider", "barrinha de arrastar", "bolinha de arrastar"],
        &["Mostrar o valor atual do slider e aceitar as setas do teclado"],
    ),
    item(
        "date picker",
        &[
            "date picker",
            "calendario de escolher",
            "calendarinho",
            "escolher a data",
        ],
        &["Aceitar também a data digitada e bloquear datas inválidas"],
    ),
    item(
        "formulário",
        &[
            "formulario",
            "formularios",
            "campos de preencher",
            "ficha de cadastro",
            "tela de cadastro",
        ],
        &[
            "Validar cada campo com mensagem de erro ao lado dele",
            "Preservar o que foi digitado quando houver erro",
        ],
    ),
    item(
        "placeholder",
        &[
            "placeholder",
            "textinho cinza",
            "texto apagado dentro do campo",
        ],
        &["Manter um rótulo visível além do placeholder"],
    ),
    item(
        "autocomplete",
        &[
            "autocomplete",
            "vai completando",
            "sugere enquanto digita",
            "aparece sugestao enquanto digita",
        ],
        &["Permitir escolher a sugestão pelo teclado e tratar busca sem resultado"],
    ),
    item(
        "barra de busca",
        &[
            "barra de busca",
            "barra de pesquisa",
            "campo de busca",
            "campo de pesquisa",
            "lupinha",
        ],
        &["Mostrar estado de carregando e de nenhum resultado na busca"],
    ),
    item(
        "skeleton",
        &[
            "skeleton",
            "cinza piscando enquanto carrega",
            "esqueleto carregando",
            "blocos cinzas carregando",
        ],
        &["Dar ao skeleton o mesmo formato do conteúdo final"],
    ),
    item(
        "spinner",
        &[
            "spinner",
            "rodinha girando",
            "bolinha girando",
            "rodinha de carregar",
            "rodinha carregando",
        ],
        &["Mostrar o spinner só em esperas perceptíveis e bloquear cliques repetidos"],
    ),
    item(
        "barra de progresso",
        &[
            "barra de progresso",
            "barrinha de progresso",
            "barrinha que enche",
            "barra que vai enchendo",
        ],
        &["Mostrar a etapa ou porcentagem junto da barra de progresso"],
    ),
    item(
        "empty state",
        &[
            "empty state",
            "tela vazia",
            "quando nao tem nada",
            "quando esta vazio",
        ],
        &["Explicar no empty state por que está vazio e oferecer a próxima ação"],
    ),
    item(
        "badge",
        &[
            "badge",
            "bolinha vermelha",
            "bolinha com numero",
            "numerozinho em cima do icone",
            "etiquetinha",
        ],
        &["Limitar números altos no badge, como 99+"],
    ),
    item(
        "breadcrumb",
        &[
            "breadcrumb",
            "caminho da pagina",
            "caminhozinho em cima",
            "caminho em cima",
        ],
        &["Tornar clicáveis os níveis anteriores do breadcrumb"],
    ),
    item(
        "paginação",
        &["paginacao", "numeros das paginas", "passar de pagina"],
        &["Mostrar a página atual e o total"],
    ),
    item(
        "scroll infinito",
        &[
            "scroll infinito",
            "vai carregando quando desce",
            "carrega mais quando desce",
            "rolagem infinita",
        ],
        &["Preservar a posição ao voltar para a lista"],
    ),
    item(
        "header fixo (sticky)",
        &[
            "sticky",
            "fica grudado em cima",
            "cabecalho fixo",
            "fica fixo quando desce",
            "fica preso em cima",
        ],
        &["Evitar que o header fixo cubra títulos e âncoras"],
    ),
    item(
        "footer",
        &["footer", "rodape", "parte de baixo do site"],
        &["Organizar os links do footer em grupos"],
    ),
    item(
        "tabela",
        &["tabela", "tabelas"],
        &["Adaptar a tabela a telas pequenas e alinhar números à direita"],
    ),
    item(
        "dashboard",
        &["dashboard", "painel com graficos", "tela com os numeros"],
        &["Pôr os indicadores mais importantes no topo do dashboard"],
    ),
    item(
        "stepper",
        &[
            "stepper",
            "passo a passo em cima",
            "etapas em cima",
            "bolinhas das etapas",
        ],
        &["Permitir voltar uma etapa sem perder os dados"],
    ),
    item(
        "efeito de hover",
        &[
            "hover",
            "quando passa o mouse",
            "muda quando passa o mouse",
            "quando coloca o mouse em cima",
        ],
        &["Dar ao foco do teclado o mesmo destaque do hover"],
    ),
    item(
        "modo escuro",
        &[
            "modo escuro",
            "dark mode",
            "tema escuro",
            "tela preta",
            "fundo preto",
        ],
        &["Conferir o contraste dos textos nos temas claro e escuro"],
    ),
    item(
        "layout responsivo",
        &[
            "responsivo",
            "responsiva",
            "funcionar no celular",
            "no celular",
            "pro celular",
            "para o celular",
            "versao mobile",
            "mobile",
        ],
        &[
            "Conferir em 375, 768 e 1280 px, sem rolagem horizontal",
            "Usar áreas de toque de pelo menos 44 px",
        ],
    ),
    item(
        "espaçamento",
        &[
            "espacamento",
            "muito grudado",
            "tudo grudado",
            "muito junto",
            "tudo apertado",
            "muito espremido",
            "mais respiro",
        ],
        &["Usar uma escala única de espaçamento, como múltiplos de 8 px"],
    ),
    item(
        "alinhamento",
        &[
            "alinhamento",
            "torto",
            "desalinhado",
            "fora do lugar",
            "alinhado",
        ],
        &["Alinhar os elementos a um mesmo grid"],
    ),
    item(
        "hierarquia visual",
        &[
            "hierarquia visual",
            "nao sei onde olhar",
            "tudo do mesmo tamanho",
            "muita informacao",
            "tela poluida",
            "muito poluido",
        ],
        &["Dar destaque a uma ação principal por tela e reduzir o peso do restante"],
    ),
    item(
        "paleta de cores",
        &["paleta", "cores", "cor"],
        &[
            "Garantir contraste de texto de pelo menos 4,5 para 1",
            "Definir as cores como variáveis reutilizáveis",
        ],
    ),
    item(
        "tipografia",
        &[
            "tipografia",
            "letra",
            "letras",
            "tipo de fonte",
            "fonte do texto",
            "fonte da letra",
            "trocar a fonte",
            "mudar a fonte",
            "troca a fonte",
            "muda a fonte",
        ],
        &["Limitar a escala de tamanhos de fonte e manter o corpo com 16 px ou mais"],
    ),
    item(
        "border radius",
        &[
            "border radius",
            "canto arredondado",
            "cantos arredondados",
            "bordas arredondadas",
            "redondinho",
        ],
        &["Usar o mesmo raio de borda em elementos do mesmo tipo"],
    ),
    item(
        "sombra (box-shadow)",
        &["box shadow", "sombra", "sombrinha", "sombreado"],
        &["Usar sombras discretas e só para indicar elevação"],
    ),
    item(
        "gradiente",
        &["gradiente", "degrade", "cor que vai mudando"],
        &["Conferir a leitura do texto sobre todo o gradiente"],
    ),
    item(
        "microinteração",
        &[
            "microinteracao",
            "animacaozinha",
            "animacao",
            "animacoes",
            "transicao",
            "mais suave",
        ],
        &["Usar animações de 150 a 300 ms e respeitar a preferência por menos movimento"],
    ),
    item(
        "ícone",
        &["icone", "icones", "desenhinho", "simbolozinho"],
        &["Usar ícones de uma única família e dar nome acessível aos que não têm texto"],
    ),
    item(
        "tela de login",
        &["tela de login", "tela de entrar", "pagina de login"],
        &["Permitir mostrar a senha e aceitar o gerenciador de senhas"],
    ),
];

/// Falas que indicam uma melhoria geral de interface, sem apontar um elemento.
pub(super) const GENERAL: &[&str] = &[
    "ui",
    "ux",
    "ui ux",
    "front",
    "front end",
    "frontend",
    "design",
    "layout",
    "visual",
    "interface",
    "tela",
    "telas",
    "pagina",
    "paginas",
    "site",
    "mais bonito",
    "mais bonita",
    "mais moderno",
    "mais moderna",
    "aparencia",
];

pub(super) const GENERAL_IDEAS: &[&str] = &[
    "Melhorar a hierarquia visual e destacar a ação principal",
    "Padronizar espaçamentos, cores, bordas e tamanhos de texto",
    "Prever os estados de carregando, vazio, erro e sucesso",
    "Garantir uso por teclado, foco visível e contraste adequado",
    "Conferir em celular, tablet e computador",
];
