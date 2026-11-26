# USA Major Cities (100k) — Enriched USA Major Cities

WorldWideView Rust data-source package for `arcgis.662747c89e86.l0`.

ArcGIS FeatureServer layer 'Enriched_USA_Major_Cities' from 'USA Major Cities (100k)'. US capital cities or US cities with populations greater than 100,000. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=662747c89e864d448b6060a206e0fc68
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/Enriched_USA_Major_Cities/FeatureServer
- Layer: `Enriched_USA_Major_Cities` (`esriGeometryPoint`)
- Owner: `Esri_GeoInquiry_APHG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
