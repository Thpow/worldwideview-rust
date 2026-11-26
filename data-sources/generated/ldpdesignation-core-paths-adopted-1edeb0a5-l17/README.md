# LD Pdesignation — Core Paths Adopted

WorldWideView Rust data-source package for `arcgis.1edeb0a59cd9.l17`.

ArcGIS FeatureServer layer 'Core Paths Adopted' from 'LDPdesignation'. A group of layers to support LDP designation layers and National Park boundaries. This is requried for LDP2 webmap.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1edeb0a59cd94e37a08f36b8ee21d759
- Service: https://services-eu1.arcgis.com/WD0cvOmDKf7CA0Xy/arcgis/rest/services/LDPdesignation/FeatureServer
- Layer: `Core Paths Adopted` (`esriGeometryPolyline`)
- Owner: `carolinehogan_pkc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
