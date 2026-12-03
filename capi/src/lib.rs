#[rustfmt::skip]
#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{size_of, offset_of}};
    fn string(text: &str) -> (Vec<u64>, Vec<u64>, RmPauliString) {
        let mut x = vec![0; 2]; let mut z = vec![0; 2];
        let p = ricemath_pauli::parse_pauli(text, &mut x, &mut z).unwrap();
        let (n, phase) = (p.n(), u32::from(p.phase().exponent()));
        let raw = RmPauliString { n, x: x.as_mut_ptr(), z: z.as_mut_ptr(), phase };
        (x, z, raw)
    }
    // SAFETY: Each call uses live, aligned storage of the required size; invalid inputs are intentional.
    macro_rules! invoke { ($f:ident($($v:expr),*)) => {{ unsafe { $f($($v),*) } }}; }
    #[test]
    fn sizes_and_layouts() {
        for n in [1,63,64,65,16384] {
            let mut out=99;
            assert_eq!(invoke!(rm_pauli_words(n,&mut out)),0); assert_eq!(out,ricemath_pauli::words(n));
            assert_eq!(invoke!(rm_pauli_tableau_bits_len(n,&mut out)),0); assert_eq!(out,ricemath_pauli::tableau_bits_len(n).unwrap());
            assert_eq!(invoke!(rm_pauli_tableau_signs_len(n,&mut out)),0); assert_eq!(out,ricemath_pauli::tableau_signs_len(n).unwrap());
            assert_eq!(invoke!(rm_pauli_synthesis_bound(n,&mut out)),0); assert_eq!(out,ricemath_pauli::synthesis_bound(n).unwrap());
        }
        let mut out=99; assert_eq!(invoke!(rm_pauli_tableau_bits_len(0,&mut out)),257); assert_eq!(out,99);
        #[cfg(target_pointer_width="64")] {
            assert_eq!((size_of::<RmPauliString>(),offset_of!(RmPauliString,x),offset_of!(RmPauliString,z),offset_of!(RmPauliString,phase)),(32,8,16,24));
            assert_eq!((size_of::<RmPauliTableau>(),offset_of!(RmPauliTableau,bits),offset_of!(RmPauliTableau,signs)),(24,8,16));
            assert_eq!((size_of::<RmPauliGate>(),offset_of!(RmPauliGate,a),offset_of!(RmPauliGate,b)),(24,8,16));
        }
    }
    #[test]
    fn letters_support_and_identity() {
        let (_x,_z,mut p)=string("+iXYZI"); let mut out=99;
        for (q,want) in [1,2,3,0].into_iter().enumerate() { assert_eq!(invoke!(rm_pauli_letter(&p,q,&mut out)),0); assert_eq!(out,want); }
        let mut count=99; assert_eq!(invoke!(rm_pauli_weight(&p,&mut count)),0); assert_eq!(count,3);
        let mut support=[99;3]; count=99;
        assert_eq!(invoke!(rm_pauli_support(&p,support.as_mut_ptr(),2,&mut count)),5); assert_eq!((support,count),([99;3],99));
        assert_eq!(invoke!(rm_pauli_support(&p,support.as_mut_ptr(),3,&mut count)),0); assert_eq!((support,count),([0,1,2],3));
        assert_eq!(invoke!(rm_pauli_identity(&mut p)),0); assert_eq!(p.phase,0);
        assert_eq!(invoke!(rm_pauli_weight(&p,&mut count)),0); assert_eq!(count,0);
        let (_x,_z,mut p)=string(&format!("+{}","I".repeat(65)));
        for q in 0..65 { for letter in 0..4 { assert_eq!(invoke!(rm_pauli_set_letter(&mut p,q,letter)),0); assert_eq!(invoke!(rm_pauli_letter(&p,q,&mut out)),0); assert_eq!(out,letter); } }
    }
    #[test]
    fn products_and_relations() {
        for (left,right) in [("+X","+Z")].into_iter().chain(["+XYZI","-iZZXY","+IIIX"].into_iter().flat_map(|a| ["+XYZI","-iZZXY","+IIIX"].map(|b|(a,b)))) {
            let (_ax,_az,a)=string(left); let (_bx,_bz,b)=string(right);
            let (ox,oz,mut out)=string(left); let mut ex=vec![0;ricemath_pauli::words(a.n)]; let mut ez=ex.clone();
            let pa=pauli_in(&a,"a").unwrap(); let pb=pauli_in(&b,"b").unwrap();
            let mut expected=Pauli::identity(a.n,&mut ex[..],&mut ez[..]).unwrap();
            ricemath_pauli::product(&pa,&pb,&mut expected).unwrap();
            assert_eq!(invoke!(rm_pauli_product(&a,&b,&mut out)),0);
            assert_eq!(ox.get(..ricemath_pauli::words(a.n)).unwrap(),expected.x()); assert_eq!(oz.get(..ricemath_pauli::words(a.n)).unwrap(),expected.z()); assert_eq!(out.phase,u32::from(expected.phase().exponent()));
            let mut value=99; let mut inner=99;
            assert_eq!(invoke!(rm_pauli_commutes(&a,&b,&mut value)),0); assert_eq!(value,i32::from(ricemath_pauli::commutes(&pa,&pb).unwrap()));
            assert_eq!(invoke!(rm_pauli_symplectic_inner_product(&a,&b,&mut inner)),0); assert_eq!(inner,ricemath_pauli::symplectic_inner_product(&pa,&pb).unwrap());
        }
    }
    #[test]
    fn errors_preserve_outputs() {
        let (_x,_z,mut a)=string("+XYZI"); let (_x2,_z2,mut b)=string("+X"); let (_xo,_zo,mut out)=string("+XYZI");
        assert_eq!(invoke!(rm_pauli_product(&a,&b,&mut out)),514);
        assert_eq!(invoke!(rm_pauli_product(&a,&a,&mut b)),770);
        let mut value=99; assert_eq!(invoke!(rm_pauli_letter(&a,4,&mut value)),513); assert_eq!(value,99);
        assert_eq!(invoke!(rm_pauli_set_letter(&mut a,0,4)),769);
        a.phase=4; assert_eq!(invoke!(rm_pauli_product(&a,&a,&mut out)),257); a.phase=0;
        a.n=0; assert_eq!(invoke!(rm_pauli_product(&a,&a,&mut out)),257); a.n=4;
        let mut alias=a; assert_eq!(invoke!(rm_pauli_product(&a,&a,&mut alias)),769);
        assert_eq!(invoke!(rm_pauli_letter(core::ptr::null(),0,&mut value)),262);
        assert_eq!(invoke!(rm_pauli_letter(&a,0,core::ptr::null_mut())),774);
        a.x=core::ptr::null_mut(); assert_eq!(invoke!(rm_pauli_letter(&a,0,&mut value)),262); assert_eq!(value,99);
    }
    #[test]
    fn error_names_and_version() {
        assert_eq!(error_code(&Error::NotSymplectic,&[]),3); assert_eq!(error_code(&Error::Parse{position:3,reason:"r"},&[]),4);
        assert_eq!(rm_pauli_error_kind(770),2);
        for (code,name) in (0..=8).zip(["ok","invalid_input","size_mismatch","not_symplectic","parse","buffer_too_small","null_pointer","panic","unknown_error"]).chain([(99,"unknown")]) {
            // SAFETY: The export returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_pauli_error_kind_name(code)) }.to_str().unwrap(),name);
        }
        // SAFETY: The export returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_pauli_version()) }.to_str().unwrap(),ricemath_pauli::VERSION);
    }
}
