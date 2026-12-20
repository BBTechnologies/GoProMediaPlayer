# About GoProMediaPlayer
A software tool for connecting to a local GoPro via the USB connection and returning both the videos and the GPS track from each video.

Note this only supports the GPMF (GoPro Metadata Format) telemetry track in GPS9 format. This is typically for models after HERO11. GPS5 format is used for earlier models and therefore this program is not for you.

## Quick Summary to get started
You are probably here because you want to download all the GoPro videos and telemetry track. Here are the necessary steps:

1. Get your GoPro serial number from the device.  Scroll to **Preferences** -> **About** --> **Camera Info**.
2. Plug the USB into the computer and select Allow USB data access 
3. Run `./GoProMediaPlayer  --serial-number <serial_number> process `.  The .MP4 videos and telemetry are saved locally in the `./downloads` folder. 

The extracted telemetry is in CSV, GPX and GeoJSON formats.

![see](./images/img.png)

## GoPro USB Interface
The GoPro supports the ability to retrieve data (including video files) from a USB connection to a computer.  

After connecting the device to the computer, a HTTP server is enabled on the device and a client application on the computer can issue commands to the REST API.   

The IP address for USB connections is 172.2X.1YZ.51:8080 where XYZ are the last three digits of the camera's serial number.  The serial number is obtained from the GoPro menu. Go to **Preferences** -> **About** --> **Camera Info**.

## Supported Commands to the GoPro
The commands currently implemented:

* Get Camera State - GET /gopro/camera/state 
* Get Media List - GET /gopro/media/list
* Download a file - GET /videos/DCIM/{directory}/{filename}

## How to run individual commands 
```
RUST_LOG=info ./target/debug/GoProMediaPlayer status
```

## References
The first two references are formal GoPro API references. The telemetry-parser is used for parsing the telemetry track in GPS9 format.
1. https://gopro.github.io/OpenGoPro/docs/#wifi
2. https://gopro.github.io/OpenGoPro/http/
3. https://github.com/AdrianEddy/telemetry-parser
