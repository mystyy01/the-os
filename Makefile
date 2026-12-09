LD = x86_64-elf-ld
NASM = nasm
CARGO = cargo +nightly

BUILD_DIR = build
LWEXT4_DIR = vendors/lwext4
LWEXT4_BUILD = $(BUILD_DIR)/lwext4
LWEXT4_LIB = $(LWEXT4_BUILD)/src/liblwext4.a
LWEXT4_INPUTS = $(shell find $(LWEXT4_DIR)/src $(LWEXT4_DIR)/include -type f) $(LWEXT4_DIR)/CMakeLists.txt $(LWEXT4_DIR)/toolchain/x86_64-none.cmake
ISO_DIR = isodir
BOOT_ASM = kernel/boot/boot.asm
BOOT_OBJ = $(BUILD_DIR)/boot.o
LINKER_SCRIPT = kernel/linker.ld
KERNEL_BIN = $(ISO_DIR)/boot/kernel.bin
RUST_LIB = kernel/target/x86_64-unknown-none/debug/libkernel.a
ISO = kernel.iso
P2_IMG = $(BUILD_DIR)/ext4part.img

# Userspace workspace. build_user builds one member, strips it, then patches
# e_ident[EI_OSABI] (offset 7) to 0xAE so the kernel's ELF loader accepts it as a
# the-os binary. Output: user/dist/<name>.elf. Adding a program = one line in the
# `user` target below (plus the crate + workspace member entry).
STRIP = x86_64-elf-strip
USER_DIR = user
USER_TGT = $(USER_DIR)/target/x86_64-unknown-none/debug
USER_DIST = $(USER_DIR)/dist

# $(call build_user,<crate-name>) -> $(USER_DIST)/<crate-name>.elf
define build_user
	cd $(USER_DIR) && $(CARGO) build -p $(1)
	mkdir -p $(USER_DIST)
	$(STRIP) -s -o $(USER_DIST)/$(1).elf $(USER_TGT)/$(1)
	printf '\xae' | dd of=$(USER_DIST)/$(1).elf bs=1 seek=7 count=1 conv=notrunc status=none
endef

.PHONY: all clean run run-debug rust user lwext4

all: $(ISO)

$(LWEXT4_LIB): $(LWEXT4_INPUTS)
	mkdir -p $(LWEXT4_BUILD)
	cd $(LWEXT4_BUILD) && cmake $(CURDIR)/$(LWEXT4_DIR) \
		-DCMAKE_TOOLCHAIN_FILE=$(CURDIR)/$(LWEXT4_DIR)/toolchain/x86_64-none.cmake \
		-DLIB_ONLY=1 \
		-DCMAKE_BUILD_TYPE=Release \
		-DCMAKE_POLICY_VERSION_MINIMUM=3.5
	$(MAKE) -C $(LWEXT4_BUILD) lwext4

lwext4: $(LWEXT4_LIB)

$(BUILD_DIR)/boot.o: $(BOOT_ASM)
	mkdir -p $(BUILD_DIR)
	$(NASM) -f elf64 $< -o $@

$(BUILD_DIR)/ap_trampoline.bin: kernel/boot/ap_trampoline_thingy_haha_i_love_the_word_trampoline.asm
	mkdir -p $(BUILD_DIR)
	$(NASM) -f bin $< -o $@

user: $(LWEXT4_LIB)
	$(call build_user,vfs)
	$(call build_user,logger)
	$(call build_user,crashlogger)
	$(call build_user,kbd)
	$(call build_user,shell)
	$(call build_user,ata)
	$(call build_user,fs)
	$(call build_user,echo)
	$(call build_user,echo_local)
	$(call build_user,bench)
	$(call build_user,pci)
	$(call build_user,usb)
	$(call build_user,ramdisk)
	$(call build_user,i915)
	$(call build_user,threadtest)
	$(call build_user,primitive-stress)
	$(call build_user,the-initializer)

rust: user
	cd kernel && $(CARGO) build

$(KERNEL_BIN): $(BOOT_OBJ) $(BUILD_DIR)/ap_trampoline.bin rust
	mkdir -p $(ISO_DIR)/boot
	$(LD) -n --gc-sections -T $(LINKER_SCRIPT) -o $@ $(BOOT_OBJ) $(RUST_LIB)

$(ISO): $(KERNEL_BIN) $(P2_IMG)
	cp $(P2_IMG) $(ISO_DIR)/boot/rootfs.img
	grub-mkrescue -o $@ $(ISO_DIR)

FSROOT = fsroot
FSROOT_BIN = $(FSROOT)/bin
EXCLUDE_BIN = vfs ata fs pci usb ramdisk the-initializer

.PHONY: fsroot-bin

fsroot-bin: user
	mkdir -p $(FSROOT_BIN)
	for f in $(USER_DIST)/*.elf; do \
		name=$$(basename $$f .elf); \
		case " $(EXCLUDE_BIN) " in *" $$name "*) ;; *) cp $$f $(FSROOT_BIN)/$$name ;; esac; \
	done

disk.img: $(FSROOT)/hello.txt fsroot-bin
	truncate -s 64M disk.img
	mke2fs -q -t ext4 -F -O ^64bit,^metadata_csum,^orphan_file,^has_journal -d $(FSROOT) disk.img

USB_IMG = usb.img
ESP_IMG = $(BUILD_DIR)/esp.img
GRUB_EFI = $(BUILD_DIR)/BOOTX64.EFI
GRUB_EMBED = $(BUILD_DIR)/grub-embed.cfg

.PHONY: usb-img

$(GRUB_EFI): Makefile
	mkdir -p $(BUILD_DIR)
	printf 'insmod part_gpt\ninsmod fat\ninsmod ext2\ninsmod all_video\nsearch --no-floppy --file --set=root /boot/kernel.bin\nmultiboot2 /boot/kernel.bin\nmodule2 /boot/rootfs.img rootfs\nboot\n' > $(GRUB_EMBED)
	grub-mkstandalone -O x86_64-efi -o $(GRUB_EFI) "boot/grub/grub.cfg=$(GRUB_EMBED)"

$(ESP_IMG): $(GRUB_EFI) $(KERNEL_BIN) $(P2_IMG)
	rm -f $(ESP_IMG)
	truncate -s 160M $(ESP_IMG)
	mkfs.fat -F 32 $(ESP_IMG)
	mmd -i $(ESP_IMG) ::/EFI ::/EFI/BOOT ::/boot
	mcopy -i $(ESP_IMG) $(GRUB_EFI) ::/EFI/BOOT/BOOTX64.EFI
	mcopy -i $(ESP_IMG) $(KERNEL_BIN) ::/boot/kernel.bin
	mcopy -i $(ESP_IMG) $(P2_IMG) ::/boot/rootfs.img

$(P2_IMG): $(FSROOT)/hello.txt fsroot-bin
	rm -f $(P2_IMG)
	truncate -s 64M $(P2_IMG)
	mke2fs -q -t ext4 -F -O ^64bit,^metadata_csum,^orphan_file,^has_journal -d $(FSROOT) $(P2_IMG)

usb-img: $(USB_IMG)

$(USB_IMG): $(ESP_IMG) $(P2_IMG)
	rm -f $(USB_IMG)
	truncate -s 240M $(USB_IMG)
	printf 'label: gpt\nunit: sectors\nstart=2048, size=327680, type=U\nstart=329728, size=131072, type=L\n' | sfdisk $(USB_IMG)
	dd if=$(ESP_IMG) of=$(USB_IMG) bs=1M seek=1 conv=notrunc
	dd if=$(P2_IMG) of=$(USB_IMG) bs=1M seek=161 conv=notrunc
	@echo "usb.img ready: p1 ESP@1MiB(160M) p2 ext4@161MiB(64M). ext4 part_offset = 168820736 bytes."

$(FSROOT)/hello.txt:
	mkdir -p $(FSROOT)
	printf 'hello from ext4!\n' > $(FSROOT)/hello.txt

QEMU = qemu-system-x86_64
QEMU_SMP = 4,sockets=1,cores=4,threads=1
QEMU_MEM = 8G
QEMU_BASE = -cdrom $(ISO) -serial stdio \
	-device qemu-xhci,id=xhci \
	-drive file=disk.img,format=raw,if=none,id=usbstick,cache=writeback \
	-device usb-storage,bus=xhci.0,drive=usbstick,removable=on

run: $(ISO) disk.img
	$(QEMU) -enable-kvm -cpu host -smp $(QEMU_SMP) -m $(QEMU_MEM) $(QEMU_BASE)

run-debug: $(ISO) disk.img
	$(QEMU) -cpu qemu64 -smp $(QEMU_SMP) -m $(QEMU_MEM) $(QEMU_BASE) -no-reboot -no-shutdown -s -S

# UEFI loader. QEMU serves build/esp/ as a FAT drive, so no image is needed.
# OVMF_FD is exported by the flake's dev shell.
LOADER_EFI = loader/target/x86_64-unknown-uefi/debug/loader.efi
ESP_DIR = $(BUILD_DIR)/esp
BOOT_CFG = config/boot.cfg

BOOT_PART_DIR = $(BUILD_DIR)/bootpart
BOOT_PART_IMG = $(BUILD_DIR)/bootpart.img
BOOT_DISK = $(BUILD_DIR)/bootdisk.img
BOOT_FS_UUID = 5d1e2c7a-3b8f-4e61-9a24-c0f7b3e8d915

RTEST_ESP_IMG = $(BUILD_DIR)/rtest-esp.img
RTEST_IMG = rtest.img

.PHONY: loader run-loader bootdisk rtest-img run-rtest-img

loader:
	cd loader && $(CARGO) build
	mkdir -p $(ESP_DIR)/EFI/BOOT $(ESP_DIR)/the-os
	cp $(LOADER_EFI) $(ESP_DIR)/EFI/BOOT/BOOTX64.EFI
	cp $(BOOT_CFG) $(ESP_DIR)/the-os/boot.cfg

$(BOOT_DISK):
	$(MAKE) $(KERNEL_BIN) $(P2_IMG)
	rm -rf $(BOOT_PART_DIR)
	mkdir -p $(BOOT_PART_DIR)/boot
	cp $(KERNEL_BIN) $(BOOT_PART_DIR)/boot/kernel.elf
	cp $(USER_DIST)/the-initializer.elf $(BOOT_PART_DIR)/boot/init.elf
	cp $(USER_DIST)/pci.elf $(BOOT_PART_DIR)/boot/pci.elf
	cp $(P2_IMG) $(BOOT_PART_DIR)/boot/rootfs.img
	rm -f $(BOOT_PART_IMG)
	truncate -s 64M $(BOOT_PART_IMG)
	mke2fs -q -t ext4 -F -U $(BOOT_FS_UUID) -d $(BOOT_PART_DIR) $(BOOT_PART_IMG)
	rm -f $@
	truncate -s 66M $@
	printf 'label: gpt\nunit: sectors\nstart=2048, size=131072, type=L, name="boot", uuid=7f3c1a52-9b4e-4d2a-8c61-3e5f0b9d2a17\n' | sfdisk -q $@
	dd if=$(BOOT_PART_IMG) of=$@ bs=1M seek=1 conv=notrunc status=none

bootdisk:
	rm -f $(BOOT_DISK)
	$(MAKE) $(BOOT_DISK)

rtest-img: loader bootdisk
	rm -f $(RTEST_ESP_IMG) $(RTEST_IMG)
	truncate -s 160M $(RTEST_ESP_IMG)
	mkfs.fat -F 32 $(RTEST_ESP_IMG)
	mmd -i $(RTEST_ESP_IMG) ::/EFI ::/EFI/BOOT ::/the-os
	mcopy -i $(RTEST_ESP_IMG) $(LOADER_EFI) ::/EFI/BOOT/BOOTX64.EFI
	mcopy -i $(RTEST_ESP_IMG) $(BOOT_CFG) ::/the-os/boot.cfg
	truncate -s 240M $(RTEST_IMG)
	printf 'label: gpt\nunit: sectors\nstart=2048, size=327680, type=U\nstart=329728, size=131072, type=L\n' | sfdisk -q $(RTEST_IMG)
	dd if=$(RTEST_ESP_IMG) of=$(RTEST_IMG) bs=1M seek=1 conv=notrunc status=none
	dd if=$(BOOT_PART_IMG) of=$(RTEST_IMG) bs=1M seek=161 conv=notrunc status=none
	@echo "$(RTEST_IMG) ready: p1 ESP (loader + boot.cfg), p2 ext4 fs_uuid=$(BOOT_FS_UUID)"

run-rtest-img: rtest-img
	$(QEMU) -enable-kvm -cpu host -smp $(QEMU_SMP) -m 2G -bios $(OVMF_FD) -drive format=raw,file=$(RTEST_IMG) -serial stdio -no-reboot -d cpu_reset -D $(BUILD_DIR)/qemu.log

run-loader: loader bootdisk
	$(QEMU) -enable-kvm -cpu host -smp $(QEMU_SMP) -m 2G -bios $(OVMF_FD) -drive format=raw,file=fat:rw:$(ESP_DIR) -drive format=raw,file=$(BOOT_DISK) -serial stdio -no-reboot -d cpu_reset -D $(BUILD_DIR)/qemu.log

clean:
	rm -rf $(BUILD_DIR) $(KERNEL_BIN) $(ISO) $(USER_DIST)
	cd kernel && $(CARGO) clean
	cd loader && $(CARGO) clean
	cd $(USER_DIR) && $(CARGO) clean
