# Vaccine regionalt data — vacc reg map

WorldWideView Rust data-source package for `arcgis.c973886c73b8.l0`.

ArcGIS FeatureServer layer 'vacc_reg_map' from 'Vaccine regionalt data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c973886c73b8454d9dd1accd10ab34a4
- Service: https://services5.arcgis.com/Hx7l9qUpAnKPyvNz/arcgis/rest/services/Vaccine_regionalt_data/FeatureServer
- Layer: `vacc_reg_map` (`esriGeometryPolygon`)
- Owner: `MKTH_SSerumInstitut`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
