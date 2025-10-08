#![allow(non_snake_case)]

//use windows::core::w;
use rand::Rng;
use windows::core::{Result};
use crate::convert2utf16;
use windows::{
    core::*, Win32::{Foundation::*,Storage::FileSystem::{ReadFile, WriteFile,CreateFileW,FILE_ATTRIBUTE_NORMAL, FILE_SHARE_MODE, OPEN_EXISTING}},
};

pub fn build() -> Result<HANDLE> {
    let str = "\\\\.\\pipe\\mynamedpipe";
    let name = convert2utf16::convertutf8toutf16(str);
    let h_pipe = unsafe{ CreateFileW(
        PCWSTR(name.as_ptr()),
        GENERIC_WRITE.0 | GENERIC_READ.0,
        //FILE_SHARE_READ | FILE_SHARE_WRITE, 
        FILE_SHARE_MODE(0),
        None, 
        OPEN_EXISTING, 
        FILE_ATTRIBUTE_NORMAL, 
        None
    )}?;
    Ok(h_pipe)
}

pub fn read_pipe(h_pipe: HANDLE){
    let mut lpnumberofbytesread = 0u32;
    let mut lpbuffer  = vec![0u8; 512];
    let mut mess = String::new();
    loop{
        if let Err(_err) = unsafe { 
            ReadFile(
                h_pipe, 
                Some(& mut lpbuffer), 
                Some( & mut lpnumberofbytesread), 
                None
        )} {
            println!("{:?}", _err);
        };
        if lpnumberofbytesread == 0 {
            break;
        }else{
            let mut stt = lpbuffer[0];
            let start = 1 ;
            let end = lpnumberofbytesread as usize;
            let  lpbuffer_read: Vec<u8> = lpbuffer[start..end].to_vec();
            let str2 = String::from_utf8_lossy(&lpbuffer_read);
            mess.push_str(&str2);
            if stt == 1 {
                break;
            }
        }
    }
    println!("{mess}");
    return;
}

pub fn write_pipe (h_pipe: HANDLE) {
    let str1 = String::from("- Cách hiểu thứ nhất (đoạn ý): Đoạn văn được dùng với ý nghĩa để chỉ sự phân đoạn nội dung, phân đoạn ý của văn bản. Một văn bản bao gồm nhiều đoạn văn: Đoạn mở đầu văn bản, những đoạn khai triển văn bản, đoạn kết thúc văn bản. Mỗi đoạn phải có sự hoàn chỉnh nhất định nào đó về mặt ý, về mặt nội dung. Nhưng thế nào là một nội dung, một ý hoàn chỉnh thì không có tiêu chí để xác định rõ ràng. Một văn bản, tuỳ theo người đọc cảm nhận mà phân chia ra thành các đoạn, sự phân chia có thể không thống nhất giữa những người đọc: có người chia theo ý lớn, có người chia theo ý nhỏ. Ý lớn là đoạn bài có hai hoặc ba ý nhỏ được khai triển từ ý lớn, bao gồm hai hoặc ba đoạn văn ngắn, mỗi đoạn ngắn đó là một ý nhỏ, các đoạn này hợp ý với nhau thành một ý lớn; ý nhỏ là ý được khai triển từ ý lớn, về mặt nội dung chỉ triển khai theo một phương diện, một hướng cụ thể, mỗi ý nhỏ là một đoạn.Cách hiểu này khiến cho cách phân đoạn thiếu tính khách quan. Với cách hiểu này, diện mạo đoạn văn không được xác định (đoạn văn bắt đầu từ đâu, như thế nào, các câu văn trong đoạn có mối liên kết với nhau như thế nào,…) cho nên việc xây dựng đoạn văn trở nên khó khăn, phức tạp, khó rèn luyện các thao tác để trở thành kĩ năng kĩ xảo.- Cách hiểu thứ hai (đoạn lời): Đoạn văn được hiểu là sự phân chia văn bản thành những phần nhỏ, hoàn toàn dựa vào dấu hiệu hình thức: một đoạn văn bao gồm những câu văn nằm giữa hai dấu chấm xuống dòng.Cách hiểu này không tính tới tiêu chí nội dung, cơ sở ngữ nghĩa của đoạn văn. Với cách hiểu này, việc rèn luyện xây dựng đoạn văn càng trở nên mơ hồ, khó xác định vì đoạn văn không được xây dựng trên một cơ sở chung nào vì hình thức bao giờ cũng phải đi đôi với nội dung, bao chứa một nội dung nhất định và phù hợp với nội dung mà nó bao chứa.- Cách hiểu thứ ba (đoạn văn xét thao cả hai tiêu chí về ý và về lời): Đoạn văn vừa là kết quả của sự phân đoạn văn bản về nội dung ( dựa trên cơ sở logic ngữ nghĩa) vừa là kết quả của sự phân đoạn về hình thức ( dựa trên dấu hiệu hình thức thể hiện văn bản).");

    let mut rng = rand::thread_rng();      // tạo bộ sinh random mặc định
    let n:i32 = rng.gen_range(1..=10);
    let m  = n.to_string();
    let mut str2 = String::from("i am client 2 and random ");
    str2.push_str(&m);
    str2.push_str(" ");
    str2.push_str(&str1);
    println!("{str2} : đây là thông điệp gửi đi");
    let mut numberofbytewritetten:u32 = 0;     
    let bufferWrite = str2.as_bytes(); // chuỗi sau chuyển đổi
    let  size_to_write:usize = bufferWrite.len();   // số byte gửi
    let mut start: usize =0 ; // bắt đầu
    let mut end:usize = start+512 ; // kết thúc lần 1
    let mut size_check: usize= size_to_write;  // 
    let mut number_write: usize = size_to_write / 511;
    let phan_du: usize = size_to_write % 511;
    if phan_du !=0 {
        number_write += 1 ;
    }
    while number_write != 0 {

        let end2 = std::cmp::min(end, size_to_write); 
        end = end2;
        let mut vector_small = bufferWrite[start..end-1].to_vec();
        
        vector_small.insert(0, number_write as u8);
        start = end;
        end = start + 511;


        let str = String::from_utf8_lossy(&vector_small);
        number_write -=1;
        if let Err(_err) = unsafe{ WriteFile(
            h_pipe,
            Some(& vector_small),
            Some(&mut numberofbytewritetten),
            None
        )} {
            println!("lỗi ghi gile {:?}", _err);
            return;
        }
    };
    return;
}


pub fn write_pipe2 (h_pipe: HANDLE) {
        let str2 = String::from("- Cách hiểu thứ nhất (đoạn ý): Đoạn văn được dùng với ý nghĩa để chỉ sự phân đoạn nội dung, phân đoạn ý của văn bản. Một văn bản bao gồm nhiều đoạn văn: Đoạn mở đầu văn bản, những đoạn khai triển văn bản, đoạn kết thúc văn bản. Mỗi đoạn phải có sự hoàn chỉnh nhất định nào đó về mặt ý, về mặt nội dung. Nhưng thế nào là một nội dung, một ý hoàn chỉnh thì không có tiêu chí để xác định rõ ràng. Một văn bản, tuỳ theo người đọc cảm nhận mà phân chia ra thành các đoạn, sự phân chia có thể không thống nhất giữa những người đọc: có người chia theo ý lớn, có người chia theo ý nhỏ. Ý lớn là đoạn bài có hai hoặc ba ý nhỏ được khai triển từ ý lớn, bao gồm hai hoặc ba đoạn văn ngắn, mỗi đoạn ngắn đó là một ý nhỏ, các đoạn này hợp ý với nhau thành một ý lớn; ý nhỏ là ý được khai triển từ ý lớn, về mặt nội dung chỉ triển khai theo một phương diện, một hướng cụ thể, mỗi ý nhỏ là một đoạn.Cách hiểu này khiến cho cách phân đoạn thiếu tính khách quan. Với cách hiểu này, diện mạo đoạn văn không được xác định (đoạn văn bắt đầu từ đâu, như thế nào, các câu văn trong đoạn có mối liên kết với nhau như thế nào,…) cho nên việc xây dựng đoạn văn trở nên khó khăn, phức tạp, khó rèn luyện các thao tác để trở thành kĩ năng kĩ xảo.- Cách hiểu thứ hai (đoạn lời): Đoạn văn được hiểu là sự phân chia văn bản thành những phần nhỏ, hoàn toàn dựa vào dấu hiệu hình thức: một đoạn văn bao gồm những câu văn nằm giữa hai dấu chấm xuống dòng.Cách hiểu này không tính tới tiêu chí nội dung, cơ sở ngữ nghĩa của đoạn văn. Với cách hiểu này, việc rèn luyện xây dựng đoạn văn càng trở nên mơ hồ, khó xác định vì đoạn văn không được xây dựng trên một cơ sở chung nào vì hình thức bao giờ cũng phải đi đôi với nội dung, bao chứa một nội dung nhất định và phù hợp với nội dung mà nó bao chứa.- Cách hiểu thứ ba (đoạn văn xét thao cả hai tiêu chí về ý và về lời): Đoạn văn vừa là kết quả của sự phân đoạn văn bản về nội dung ( dựa trên cơ sở logic ngữ nghĩa) vừa là kết quả của sự phân đoạn về hình thức ( dựa trên dấu hiệu hình thức thể hiện văn bản).");
        //let str2 = String::from("hello client, iam server");
        let buffer_to_write = str2.as_bytes();
        let mut lpnumberofbyteswritten: u32 = 0;
        if let Err(_err) = unsafe { WriteFile(h_pipe, Some(&buffer_to_write), Some(&mut lpnumberofbyteswritten), None)}{
             println!("lỗi ghi gile {:?}", _err);
        }else{
            return;
        }
        // let mut numberofbytewritetten:u32 = 0;     
        // let bufferWrite = str2.as_bytes();
        // let  size_to_write:usize   = bufferWrite.len();  
        // let mut start: usize =0 ;
        // let mut end:usize = start+512 ;
        // let mut size_check: usize= size_to_write;
        // let stt = 0;
        // let mut number_write: usize = size_to_write / 512;
        // let phan_du: usize = size_to_write % 512;
        // if phan_du !=0 {
        //     number_write += 1 ;
        // }
        // while size_check >0 {

        //     let end2 = std::cmp::min(end, size_to_write); 

        //     let mut vector_small = bufferWrite[start..end2].to_vec();
        //     vector_small.insert(0, number_write as u8);
        //     vector_small.insert(0, stt);

        //     start = end;
        //     end = start + 512;
        //     size_check -= 512;

        //     if let Err(_err) = unsafe{ WriteFile(
        //         h_pipe,
        //         Some(& vector_small),
        //         Some(&mut numberofbytewritetten),
        //         None
        //     )} {
        //         println!("lỗi ghi gile {:?}", _err);
        //         return;
        //     }
        // };
}


pub fn readPipe(h_pipe: HANDLE){
    let mut lpnumberofbytesread = 0u32;
    let mut lpbuffer  = vec![0u8; 512];
    loop{
        if let Err(_err) = unsafe {ReadFile(
            h_pipe, 
            Some(& mut lpbuffer), 
            Some( & mut lpnumberofbytesread), 
            None
        )} {
            if "No process is on the other end of the pipe." == _err.message()  ||
                "The pipe has been ended." == _err.message()
            {
                println!("pipe đã được server đóng");
            }else{
                println!("  lỗi nằm ở đây {:?}", _err);
            }

        };
        if lpnumberofbytesread == 0 {
            break;
        }else{
            println!("{lpnumberofbytesread:?}");
            match std::str::from_utf8(&lpbuffer) {
                Ok(s) => println!("Chuỗi đọc được: \n {}", s),
                Err(e) => println!("Lỗi chuyển đổi: {}", e),
            }
        }
    }
}
pub fn writePipe (h_pipe: HANDLE, str : &str) {
    let str2 = String::from("hello server, iam client:  The maximum number of bytes collected on the client computer before transmission to the server. This parameter must be NULL if the specified pipe handle is to the server end of a named pipe or if client and server processes are on the same machine. This parameter is ignored if the client process specifies the FILE_FLAG_WRITE_THROUGH flag in the CreateFile function when the handle was created. This parameter can be NULL if the collection count is not being set.[in, optional] lpCollectDataTimeoutThe maximum time, in milliseconds, that can pass before a remote named pipe transfers information over the network. This parameter must be NULL if the specified pipe handle is to the server end of a named pipe or if client and server processes are on the same computer. This parameter is ignored if the client process specified the FILE_FLAG_WRITE_THROUGH flag in the CreateFile function when the handle was created. This parameter can be NULL if the collection count is not being set.");
    let str3 = str.to_string();
    let mut numberofbytewritetten:u32 = 0;     
    let bufferWrite = str3.as_bytes(); // đổi từ str2
    if let Err(_err) = unsafe{ WriteFile(
            h_pipe,
            Some(& bufferWrite),
            Some(&mut numberofbytewritetten),
            None
    )} {
        println!("{:?}", _err);
        return;
    }
}

