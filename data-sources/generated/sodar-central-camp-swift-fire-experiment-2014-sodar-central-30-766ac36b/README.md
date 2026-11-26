# SODAR (Central) — Sodar central 30

WorldWideView Rust data-source package for `arcgis.766ac36b7202.l0`.

ArcGIS FeatureServer layer 'Sodar_central_30' from 'SODAR (Central): Camp Swift Fire Experiment 2014'. This data publication contains measurements from a Sound Detecting and Ranging (SODAR) unit collected as part of a prescribed fire research campaign conducted at the Camp Swift Military Base in Bastrop County, Texas on January 15, 2014.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=766ac36b72024c99983a5b7c4e1a8788
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/20180306_Sodar_AGOL/FeatureServer
- Layer: `Sodar_central_30` (`esriGeometryPoint`)
- Owner: `USFSPacNWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
