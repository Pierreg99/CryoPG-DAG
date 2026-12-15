export interface Analysis { canonical:string; order:string[]; critical:{duration:string;nodes:string[]}; }
export declare class DagClient { constructor(base:string); analyze(ir:string):Promise<Analysis>; }
