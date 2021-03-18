path="/home/berke/data/sdr/f466-3.iq";
fd=fopen(path,"rb");
x=fread(fd,100000,"uint8");
fclose(fd);
