# Djbowlin Final AGOL — airports

WorldWideView Rust data-source package for `arcgis.bf5bdff59390.l0`.

ArcGIS FeatureServer layer 'airports' from 'Djbowlin Final AGOL'. Hosted feature layer for GIS 510 Final Project. Displays benthic habitat in Bogue Sound, NC and potential areas for oyster reef sentinel sites.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf5bdff5939046b895a5130c0aec4ae7
- Service: https://services1.arcgis.com/aT1T0pU1ZdpuDk1t/arcgis/rest/services/Djbowlin_Final_AGOL/FeatureServer
- Layer: `airports` (`esriGeometryPoint`)
- Owner: `djbowlin_NCSU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
