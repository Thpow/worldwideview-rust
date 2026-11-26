# CA GIS dataset compilation calstart — CA Freeways 2022

WorldWideView Rust data-source package for `arcgis.06ae8735aaae.l0`.

ArcGIS FeatureServer layer 'CA_Freeways_2022' from 'CA GIS dataset compilation calstart'. Frequently used GIS datasets in CALSTART deliverables including: - CalEnviroScreen 4.0 - Freeways - DACs (SB 535 & AB 1550) - Tribe Territories - Utility Territories - Air Quality Districts Check layer metadata for more information and credits

- ArcGIS item: https://www.arcgis.com/home/item.html?id=06ae8735aaae4090b3373289cb8a00e1
- Service: https://services5.arcgis.com/DUEds7wHxhV5Wos2/arcgis/rest/services/Frequent_Datasets_California/FeatureServer
- Layer: `CA_Freeways_2022` (`esriGeometryPolyline`)
- Owner: `rogerly`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
