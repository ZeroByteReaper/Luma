<p align="center">
  <img src="docs/images/luma.png" width="74" height="74" alt="">
</p>

<h1 align="center">Luma</h1>

<p align="center">
  <strong>Tenha de volta o menu Iniciar com blocos que você organiza do seu jeito no Windows 11.</strong><br>
  Encontre aplicativos pelo nome ou em pinyin e deixe suas ferramentas favoritas à mão.
</p>

<p align="center">
  <img src="docs/badges/version.svg" alt="version v0.16.0">
  <img src="docs/badges/windows.svg" alt="Windows 11 x64">
  <img src="docs/badges/rust.svg" alt="built with Rust">
  <img src="docs/badges/render.svg" alt="UI Direct2D">
  <img src="docs/badges/size.svg" alt="exe 3.60 MiB">
  <a href="LICENSE"><img src="docs/badges/license.svg" alt="license AGPL-3.0-only"></a>
</p>

<p align="center">
  <a href="README.en.md">English</a> ·
  <a href="README.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.es.md">Español</a> ·
  <strong>Português (Brasil)</strong> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.ko.md">한국어</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/menu-dark.gif">
    <img src="docs/images/menu-light.gif" width="860" alt="O Luma se expande a partir do botão Iniciar. Um brilho suave acompanha o ponteiro e o menu se recolhe até o botão.">
  </picture>
</p>

<p align="center">
  <a href="#primeiros-passos">Primeiros passos</a> ·
  <a href="#recursos-em-ação">Recursos em ação</a> ·
  <a href="#perguntas-frequentes">Perguntas frequentes</a> ·
  <a href="#compilar-a-partir-do-código-fonte">Compilar a partir do código-fonte</a> ·
  <a href="docs/guide.md">Manual (chinês simplificado)</a>
</p>

## Primeiros passos

**[Baixar Luma.exe · Windows 11 x64](https://github.com/ZeroByteReaper/Luma/releases/download/v0.16.0/Luma.exe)**

Clique duas vezes em `Luma.exe` para abrir o Luma. O ícone já está incluído no executável. Não é preciso instalar nada nem baixar outros arquivos. Você também pode [compilar o Luma a partir do código-fonte](#compilar-a-partir-do-código-fonte).

O Luma oferece os 10 idiomas listados acima. A opção padrão **Usar o idioma do sistema** usa o idioma de exibição do Windows ou o inglês caso o idioma não esteja disponível. Para trocar de idioma, clique no globo no topo do guia. A mudança é imediata e fica salva separadamente das opções de inicialização. No modo de prévia, ela não é salva.

Na primeira execução, escolha como abrir o Luma em “Inicialização” e clique em “Começar”. Para experimentar, mantenha o menu do Windows, digite o nome de um aplicativo e pressione <kbd>Enter</kbd> para abri-lo.

| Opção de inicialização | Abrir ou ocultar o Luma | Ao clicar no botão Iniciar da barra de tarefas |
| --- | --- | --- |
| Manter o menu Iniciar do Windows (padrão em novas instalações) | <kbd>Ctrl</kbd> + <kbd>Win</kbd> | Abre o menu do Windows |
| Substituir o menu Iniciar | <kbd>Win</kbd> ou <kbd>Ctrl</kbd> + <kbd>Esc</kbd> | Abre ou oculta o Luma |

**Ao substituir o menu, basta pressionar <kbd>Win</kbd>.** Nesse modo, <kbd>Ctrl</kbd> + <kbd>Win</kbd> deixa de abrir o Luma. Para mudar o idioma ou o modo de abertura, clique na engrenagem no canto superior direito e selecione “Idioma, inicialização e guia”. A opção “Sair do Luma” também restaura o menu do Windows na hora.

## Por que usar o Luma

- **Cada bloco no seu lugar.** Coloque o terminal ao lado do editor, use o bloco largo para o relógio e deixe espaço para sua próxima ferramenta. O Luma mantém a organização ao reabrir o menu.
- **Digite o nome que lembrar.** Para encontrar a calculadora, digite `Calculadora` ou `calc`. Novos aplicativos aparecem em “Adições recentes”. Clique em “A–Z” para ir direto a uma letra.
- **Busque aplicativos e arquivos no mesmo campo.** Pressione <kbd>Enter</kbd> para abrir o aplicativo selecionado ou <kbd>Ctrl</kbd> + <kbd>Enter</kbd> para enviar o nome do arquivo ao [Arke](https://github.com/Koimsurai/Arke). O Luma aproveita o índice de arquivos do Arke.
- **O menu se expande a partir do botão Iniciar da tela atual e volta a ele ao fechar.** Você pode desativar o efeito gênio em **Efeitos visuais**. O Luma ignora o efeito quando as animações do Windows estão desativadas.
- **O Luma libera recursos gráficos ao ocultar o menu.** A interface usa Rust, Direct2D e DirectWrite e funciona sem WebView2. Você pode desativar separadamente o vidro líquido, o brilho que acompanha o ponteiro e o efeito elástico ao arrastar.
- **Acesse suas pastas pela barra inferior.** Abra a Área de Trabalho, Downloads, Documentos ou Imagens com um clique. O menu de energia permite bloquear, hibernar, desligar ou reiniciar o computador.

## Recursos em ação

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/search.gif" width="100%" alt="A busca por jsq encontra a Calculadora. Em seguida, Ctrl + Enter busca o arquivo 报告.pdf"><br>
      <strong>Pesquisa em pinyin e busca de arquivos</strong><br>
      Filtre os aplicativos pelas iniciais em pinyin. Para procurar um arquivo, clique em “Buscar no Arke” e veja os resultados no Arke.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/tiles.gif" width="100%" alt="Ao arrastar o bloco do Explorador de Arquivos, o bloco de Configurações desliza até o espaço livre"><br>
      <strong>Os blocos abrem espaço enquanto você arrasta</strong><br>
      Arraste um aplicativo da lista à esquerda para um grupo. Clique com o botão direito para escolher o tamanho pequeno, médio, largo ou grande. Solte para salvar ou pressione Esc para cancelar.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/glass.gif" width="100%" alt="A vista das montanhas atrás do vidro muda com os ajustes de transparência e desfoque"><br>
      <strong>Ajuste o vidro à sua área de trabalho</strong><br>
      Dois controles deslizantes ajustam a transparência e o desfoque do fundo separadamente. O menu acompanha o tema claro ou escuro do Windows.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/keys.gif" width="100%" alt="Ctrl + Win abre o Luma se você mantiver o menu do Windows. Ao substituí-lo, basta pressionar Win"><br>
      <strong>Escolha como abrir o Luma</strong><br>
      Experimente Ctrl + Win antes de decidir se quer abrir o Luma pelo botão Iniciar. A inicialização automática tem uma configuração própria.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="middle">
      <img src="docs/images/genie.gif" width="100%" alt="O Luma se expande a partir do botão Iniciar e volta a ele em uma curva ao fechar">
    </td>
    <td width="50%" valign="middle">
      <strong>Efeito gênio</strong><br>
      O menu se abre a partir do botão Iniciar, à esquerda ou no centro. Quando você abre um aplicativo ou fecha o menu, ele se recolhe em uma curva até o botão. Teste velocidades de 0,5× a 2,0× no controle deslizante e veja o resultado na hora. A velocidade padrão é de 0,6×.<br><br>
      <strong>Prévia e velocidade</strong> · Conheça o Luma → Efeito gênio<br>
      <strong>Ativar ou desativar</strong> · Engrenagem → Efeitos visuais → Efeito gênio
    </td>
  </tr>
</table>

Essas animações fazem parte do guia do Luma. Para revê-las, abra o menu da engrenagem e selecione “Idioma, inicialização e guia → Conheça o Luma”.

### Buscar arquivos com o Arke

1. Instale o [gerenciador de arquivos Arke](https://github.com/Koimsurai/Arke) e abra Configurações → Pesquisa. As opções descritas correspondem ao Arke 0.15.1.
2. Ative a pesquisa no computador inteiro e selecione pelo menos uma unidade fixa local na lista de unidades a pesquisar.
3. No Luma, digite um nome de arquivo ou uma palavra-chave, como `报告.pdf`, e pressione <kbd>Ctrl</kbd> + <kbd>Enter</kbd>.

O Luma só envia a consulta pela [interface de linha de comando do Arke](https://github.com/Koimsurai/Arke/blob/v0.15.1/docs/integration.md) quando você solicita uma busca de arquivos. O Arke gerencia o índice e os resultados. A pesquisa de aplicativos funciona mesmo sem o Arke instalado.

## Perguntas frequentes

<details>
<summary><strong>Como volto ao meu idioma se não consigo ler o menu?</strong></summary>

Abra o PowerShell na pasta do Luma e execute `.\Luma.exe --guide`. Clique no globo ao lado de Luma, no canto superior esquerdo, e escolha **Português (Brasil)**. A primeira opção da lista reativa **Usar o idioma do sistema**.

O Windows fornece os nomes dos aplicativos. O Luma traduz os nomes padrão dos grupos de blocos e mantém os que você escolheu.

<img src="docs/images/language-menu.png" width="720" alt="Lista de idiomas ao lado de Luma com o idioma do sistema na primeira posição">

</details>

<details>
<summary><strong>Como verifico se há atualizações do Luma ou desativo a verificação automática?</strong></summary>

Abra o menu da engrenagem e procure atualizações ao lado do número da versão, na parte inferior. Um ponto vermelho na engrenagem indica uma nova versão estável. Depois de ler as novidades, você pode pedir um lembrete em 24 horas ou pular essa versão até a próxima. A verificação manual ainda encontra a versão ignorada.

A verificação automática vem ativada. O Luma consulta o [GitHub Releases](https://github.com/ZeroByteReaper/Luma/releases) em segundo plano 30 segundos após iniciar e depois a cada 24 horas. Se a consulta falhar, nenhum alerta será exibido. Para desativá-la, abra “Inicialização” no guia, desligue a verificação automática e clique em “Começar” para salvar.

A página da versão no GitHub só abre quando você clica no botão. O Luma não baixa nem instala atualizações automaticamente. A consulta não envia arquivos locais, listas de aplicativos nem pesquisas. Os modos de prévia e diagnóstico não acessam o GitHub. O estado da atualização fica em `updates-v1.json`.

</details>

<details>
<summary><strong>Como restauro o menu Iniciar do Windows ou saio do Luma?</strong></summary>

Em “Idioma, inicialização e guia”, selecione “Manter o menu Iniciar do Windows” e clique em “Começar”. Se quiser evitar que o Luma abra no próximo login, desative “Iniciar com o Windows”, salve as alterações e selecione “Sair do Luma” no menu da engrenagem.

Se o atalho não responder, execute `Luma.exe` novamente para abrir o menu ou use `.\Luma.exe --quit` na pasta do programa para sair.

</details>

<details>
<summary><strong>Por que o aplicativo que acabei de instalar ainda não aparece?</strong></summary>

O Luma detecta alterações nos atalhos do menu Iniciar e nos pacotes de aplicativos do Windows. A lista é atualizada quando o Windows termina de registrar o aplicativo. Você também pode atualizar a lista pelo menu da engrenagem em “Atualizar lista de aplicativos”. Programas portáteis sem uma entrada no menu Iniciar podem ficar fora da lista.

</details>

<details>
<summary><strong>Por que o botão “Buscar no Arke” não aparece?</strong></summary>

Confirme que a pesquisa no computador inteiro está ativa no Arke e que você selecionou uma unidade. Limpe o campo de busca do Luma e digite a consulta novamente. O Luma verifica o registro de instalação e as pastas padrão do Arke. A versão portátil em uma pasta personalizada pode passar despercebida.

</details>

<details>
<summary><strong>Por que o Luma continua no Gerenciador de Tarefas com o menu oculto?</strong></summary>

O Luma aguarda o atalho em segundo plano e mantém o índice de aplicativos e os ícones originais. Após 3 segundos com o menu oculto, libera os bitmaps grandes. Aos 15 segundos, libera também o cache de layout de texto e as camadas de vidro. Se você reabrir o menu antes, o Luma pode reutilizar esses recursos.

</details>

<details>
<summary><strong>Onde ficam o layout dos blocos e as configurações?</strong></summary>

Digite `%LOCALAPPDATA%\LumaStart` na barra de endereços do Explorador de Arquivos. Para fazer um backup da disposição dos blocos, copie `layout-v2.json`. O idioma, a aparência, o modo de abertura e a lista de aplicativos adicionados recentemente ficam em arquivos separados nessa pasta. O Windows gerencia a inicialização automática para a conta atual.

</details>

## Compilar a partir do código-fonte

No Windows 11 x64, instale a versão estável do Rust (MSVC) e o Visual Studio C++ Build Tools com o SDK do Windows. Execute estes comandos no PowerShell a partir da raiz do projeto.

```powershell
cargo test --release --locked
cargo build --release --locked
.\target\release\Luma.exe --guide
```

## Documentação e feedback

<a href="docs/images/menu-light.png">Tema claro</a> · <a href="docs/images/menu-dark.png">Tema escuro</a>

[Manual em chinês simplificado](docs/guide.md) · [Compatibilidade e diagnóstico](docs/guide.md#兼容性与诊断) · [Licenças de terceiros](THIRD-PARTY.txt)

[Guia de contribuição](CONTRIBUTING.md) · [Código de conduta](CODE_OF_CONDUCT.md) · [Relatar um problema de segurança](SECURITY.md)

Ao relatar um problema, inclua as versões do Luma e do Windows, o modo de abertura e os passos para reproduzir o problema. Se houver uma falha visual, informe também a escala da tela e os efeitos ativados. Antes de compartilhar capturas de tela ou logs de diagnóstico, confira se há dados pessoais.

## Star history

[![Luma Star History](https://api.star-history.com/svg?repos=ZeroByteReaper/Luma&type=Date)](https://www.star-history.com/#ZeroByteReaper/Luma&Date)

## Licença

O Luma é distribuído sob a [GNU Affero General Public License, somente a versão 3](LICENSE) (`AGPL-3.0-only`).
