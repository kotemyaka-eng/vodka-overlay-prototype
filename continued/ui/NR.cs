using System;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;

internal sealed partial class SettingsPanel {
    string nrStatus="";
    internal bool modelPresent=HasModel();
    internal bool compatPresent=File.Exists(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"dlss-nr-compat",Model.Name));
    bool Legacy {get{return Model.Identify(gpu)==Model.Card.Compat;}}
    bool AvailableModel {get{return modelPresent||(compatPresent&&(Legacy||gpu=="—"));}}
    bool MissingModel {get{return !AvailableModel||nrStatus.StartsWith("Install DLSS 5 NR")||nrStatus.Contains("Missing NVIDIA");}}
    static bool HasModel(){
        string folder=AppDomain.CurrentDomain.BaseDirectory;
        string[] paths={folder,Path.Combine(folder,"dlss"),Environment.GetEnvironmentVariable("LARP_DLSS_PATH"),
            Environment.GetEnvironmentVariable("LARP_STREAMLINE_DIR"),Environment.GetEnvironmentVariable("LARP_LATEWARP_PATH")};
        return paths.Any(p=>!String.IsNullOrEmpty(p)&&File.Exists(Path.Combine(p,"nvngx_dlssnr.dll")));
    }
    bool IsNeural(Setting r){return r!=null&&(r.Key=="neural_rendering"||r.Key=="neural_rendering_scale");}
    bool Unsupported(){
        return nrStatus.StartsWith("Requires GeForce")||gpu.IndexOf("GeForce GTX",StringComparison.OrdinalIgnoreCase)>=0
            ||gpu.StartsWith("Radeon",StringComparison.OrdinalIgnoreCase)||gpu.StartsWith("AMD Radeon",StringComparison.OrdinalIgnoreCase);
    }
    internal string NeuralState(){
        if(nrStatus.StartsWith("Active at ")){
            var match=Regex.Match(nrStatus,@"Active at (\d+%)");
            if(match.Success)return L("Активно · ","Active · ")+match.Groups[1].Value;
        }
        if(Unsupported())return L("Нужна GeForce RTX","Requires GeForce RTX");
        if(nrStatus.Contains("Invalid openNR")||nrStatus.Contains("signature")||nrStatus.Contains("Cannot verify all"))return L("Проверь DLL","Check DLL");
        if(nrStatus.Contains("Enable DLSS"))return L("Включи апскейлер","Enable upscaling");
        if(nrStatus.Contains("driver version"))return L("Проверь драйвер","Check driver");
        if(nrStatus.Contains("Update the NVIDIA driver"))return L("Обнови драйвер","Update driver");
        if(MissingModel)return L("Нет модели","Missing model");
        if(nrStatus.Contains("Waiting for depth"))return L("Ожидание кадра","Waiting for frame");
        if(nrStatus.Length>0)return L("Недоступно","Unavailable");
        return L("Эксперимент","Experimental");
    }
    string NeuralHelp(Setting r){
        if(nrStatus.StartsWith("Active at "))return NeuralState()+". "+r.Help;
        if(Unsupported())return L("Нужны GeForce RTX 20/30/40/50 и Windows.","Requires GeForce RTX 20/30/40/50 on native Windows.");
        if(nrStatus.Contains("Invalid openNR"))return L("Файл openNR не прошёл проверку. Проверь dlss-nr-compat\\nvngx_dlssnr.dll и перезапусти игру.","Invalid openNR model. Check dlss-nr-compat\\nvngx_dlssnr.dll and restart.");
        if(nrStatus.Contains("Enable DLSS"))return L("Включи масштабирование DLSS, FSR или XeSS.",nrStatus);
        if(nrStatus.Contains("driver version")||nrStatus.Contains("Update the NVIDIA driver"))return L("Проверь версию драйвера NVIDIA. Нужна версия 610.88 или новее. После обновления перезапусти игру.",nrStatus);
        if(nrStatus.Contains("signature")||nrStatus.Contains("Cannot verify all"))return L("Проверь подпись NVIDIA и все копии модели NGX. Файл openNR должен лежать отдельно в dlss-nr-compat.","Verify NVIDIA signatures for all NGX copies. Keep openNR separate in dlss-nr-compat.");
        if(MissingModel)return Legacy?
            L("Нужен openNR в dlss-nr-compat\\nvngx_dlssnr.dll рядом с vodka-continued.exe и драйвер 610.88 или новее. Перезапусти игру.",
              "Use openNR in dlss-nr-compat\\nvngx_dlssnr.dll next to vodka-continued.exe and driver 610.88 or newer. Restart the game."):
            L("Нужен подписанный NVIDIA файл dlss\\nvngx_dlssnr.dll рядом с vodka-continued.exe. Перезапусти игру.",
              "Use NVIDIA-signed dlss\\nvngx_dlssnr.dll next to vodka-continued.exe. Restart the game.");
        if(nrStatus.Contains("Waiting for depth"))return L("Ожидание данных движения и глубины от DLSS, FSR или XeSS. Проверь во время игры.","Waiting for depth and motion from DLSS, FSR or XeSS. Check during gameplay.");
        if(nrStatus.Contains("Insufficient local"))return L("Не хватает видеопамяти. Уменьши масштаб модели и перезапусти игру.",nrStatus);
        if(nrStatus.Length>0)return L("Нейрорендеринг недоступен. Причина в журнале Vodka. Для повторной попытки перезапусти игру.",nrStatus);
        return r.Help;
    }
}
