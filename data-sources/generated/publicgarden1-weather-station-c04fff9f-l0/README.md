# Public Garden1 — Weather Station

WorldWideView Rust data-source package for `arcgis.c04fff9fd5c8.l0`.

ArcGIS FeatureServer layer 'Weather Station' from 'PublicGarden1'. Public Garden feature service. May 2020. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c04fff9fd5c84ac59987164fcda75520
- Service: https://services9.arcgis.com/TXFkQUP5nf5AbBuK/arcgis/rest/services/PublicGarden1/FeatureServer
- Layer: `Weather Station` (`esriGeometryPoint`)
- Owner: `smcclain_cheekwood`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
