# DryCleaning Contaminated — DSCAR

WorldWideView Rust data-source package for `arcgis.c588eb831fa4.l0`.

ArcGIS FeatureServer layer 'DSCAR' from 'DryCleaning Contaminated'. North Carolina Dry-Cleaning Solvent Cleanup Act Program, Remediation Unit's site inventory where a petitioner who is a potentially responsible party has signed an agreement with the State of North Carolina to address the dry-cleaning solvent contamination. A potentially responsible party may be a current or former property owner, current or former 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c588eb831fa443b882b0a42c7f42c213
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/DryCleaning_Contaminated/FeatureServer
- Layer: `DSCAR` (`esriGeometryPoint`)
- Owner: `sbstupak_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
