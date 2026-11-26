# Glacier National Parks Fires Kyle Tanner — Fires

WorldWideView Rust data-source package for `arcgis.256dcfe355e2.l0`.

ArcGIS FeatureServer layer 'Fires' from 'Glacier_National_Parks_Fires_Kyle_Tanner'. In the summer of 2015, wildfires raged through Glacier national Park in Montana. Following fires such as these, it is critical for forest management services to measure the burn scars, as they will serve as a baseline to monitor forest regeneration.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=256dcfe355e24891853049f3098fac3b
- Service: https://services1.arcgis.com/4TXrdeWh0RyCqPgB/arcgis/rest/services/Glacier_National_Parks_Fires_Kyle_Tanner/FeatureServer
- Layer: `Fires` (`esriGeometryPolygon`)
- Owner: `kmtanner@umail.ucsb.edu_ucsb`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
