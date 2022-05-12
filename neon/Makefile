CC=arm-linux-gnueabihf-gcc-10
CXX=arm-linux-gnueabihf-g++-10

CFLAGS= -DENABLE_NE10_FIR_DECIMATE_FLOAT_NEON \
	-DENABLE_NE10_FIR_FLOAT_NEON \
	-DENABLE_NE10_FIR_INTERPOLATE_FLOAT_NEON \
	-DENABLE_NE10_FIR_LATTICE_FLOAT_NEON \
	-DENABLE_NE10_FIR_SPARSE_FLOAT_NEON \
	-DENABLE_NE10_IIR_LATTICE_FLOAT_NEON \
	-DENABLE_NE10_IMG_ROTATE_RGBA_NEON \
	-DENABLE_NE10_PHYSICS_APPLY_IMPULSE_VEC2F_NEON \
	-DENABLE_NE10_PHYSICS_COMPUTE_AABB_VEC2F_NEON \
	-DENABLE_NE10_PHYSICS_RELATIVE_V_VEC2F_NEON \
	-DNE10_ENABLE_DSP \
	-DNE10_ENABLE_HF \
	-DNE10_ENABLE_IMGPROC \
	-DNE10_ENABLE_MATH \
	-DNE10_ENABLE_PHYSICS \
	-fno-strict-aliasing \
	-O2 \
	-DNDEBUG \
	-mthumb \
	-march=armv7-a \
	-mfpu=neon \
	-funsafe-math-optimizations \
	-std=gnu99

CXXFLAGS=$(CFLAGS)

.PHONY: main

main: NE10_fft_float32.neonintrinsic.o NE10_fft_float32.neonintrinsic.o NE10_fft_float32.o NE10_fft.o NE10_fft_generic_float32.neonintrinsic.o NE10_fft_generic_float32.o NE10_fft.o
	$(CC) $^ -o main -lm

