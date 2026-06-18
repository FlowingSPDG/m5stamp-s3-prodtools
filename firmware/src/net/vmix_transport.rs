//! Embassy `TcpSocket` split halves bridged to [`edge_studiocoast_vmix`] IO traits.

use embedded_io_async::{ErrorType, Read, Write};
use edge_studiocoast_vmix::{TcpReceive, TcpSend};

pub struct EmbassyTcpWriter<W>(pub W);

impl<W> ErrorType for EmbassyTcpWriter<W>
where
    W: Write,
{
    type Error = W::Error;
}

impl<W> TcpSend for EmbassyTcpWriter<W>
where
    W: Write,
{
    async fn write(&mut self, data: &[u8]) -> Result<(), Self::Error> {
        Write::write(&mut self.0, data).await.map(|_| ())
    }

    async fn flush(&mut self) -> Result<(), Self::Error> {
        Write::flush(&mut self.0).await
    }
}

pub struct EmbassyTcpReader<R>(pub R);

impl<R> ErrorType for EmbassyTcpReader<R>
where
    R: Read,
{
    type Error = R::Error;
}

impl<R> TcpReceive for EmbassyTcpReader<R>
where
    R: Read,
{
    async fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        Read::read(&mut self.0, buf).await
    }
}
