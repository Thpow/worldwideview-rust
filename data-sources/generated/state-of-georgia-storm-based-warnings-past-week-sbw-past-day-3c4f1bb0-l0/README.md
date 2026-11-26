# State of Georgia Storm Based Warnings Past Week — sbw past day

WorldWideView Rust data-source package for `arcgis.3c4f1bb021ff.l0`.

ArcGIS FeatureServer layer 'sbw_past_day' from 'State of Georgia Storm Based Warnings Past Week'. NWS Storm Based warnings are downloaded from Iowa Environmental Mesonet using the ArcGIS Python API every hour and updated in ArcGIS Online. This data pertains to Georgia only. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c4f1bb021ff4a8aba2e49139430cb66
- Service: https://services1.arcgis.com/2iUE8l8JKrP2tygQ/arcgis/rest/services/sbw_past_day/FeatureServer
- Layer: `sbw_past_day` (`esriGeometryPolygon`)
- Owner: `rbagby_gema`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
