//! Leitor HTTP/1 de testes para respostas UTF-8 com Content-Length.
//! Os cenários de transmissão parcial continuam trabalhando com bytes diretamente.
use std::io::BufRead;

pub(super) struct HttpResponse {
    pub(super) status: u16,
    pub(super) body: String,
}

pub(super) fn read_response(reader: &mut impl BufRead) -> HttpResponse {
    let mut line = String::new();
    assert!(
        reader
            .read_line(&mut line)
            .expect("o status deveria ser legível")
            > 0,
        "a conexão encerrou sem uma resposta HTTP"
    );
    let status = line
        .split_whitespace()
        .nth(1)
        .expect("o status deveria existir")
        .parse()
        .expect("o status deveria ser numérico");
    let mut length = None;
    loop {
        line.clear();
        assert!(
            reader
                .read_line(&mut line)
                .expect("o cabeçalho deveria ser legível")
                > 0,
            "os cabeçalhos deveriam estar completos"
        );
        if line == "\r\n" {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = Some(
                value
                    .trim()
                    .parse::<usize>()
                    .expect("o tamanho deveria ser válido"),
            );
        }
    }
    // Respostas provisórias e estes status não transportam um corpo.
    let length = if status < 200 || status == 204 || status == 304 {
        0
    } else {
        length.expect("o leitor de testes requer Content-Length")
    };
    assert!(length <= 1024 * 1024, "resposta de teste acima de 1 MiB");
    let mut body = vec![0; length];
    reader
        .read_exact(&mut body)
        .expect("o corpo deveria estar completo");
    HttpResponse {
        status,
        body: String::from_utf8(body).expect("o corpo deveria ser UTF-8"),
    }
}
