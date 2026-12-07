export interface SharedProps {
    auth?: {
        user: { nombre: string; rol: string } | null;
        gestionar: boolean;
        bitacora: boolean;
    };
    [key: string]: unknown;
}

export interface Alumno {
    id: number;
    matricula: string;
    nombre: string;
    apellidos: string;
    grado: number;
    grupo: string;
}

export interface AlumnoResumen extends Alumno {
    promedio: number | null;
    examenes: number;
    presentados: number;
}

export interface Calificacion {
    id: number;
    materia: string;
    periodo: number;
    presento_examen: boolean;
    fecha_examen: string | null;
    calificacion: number | string | null;
}

export interface Pagina<T> {
    data: T[];
    from: number | null;
    to: number | null;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}
