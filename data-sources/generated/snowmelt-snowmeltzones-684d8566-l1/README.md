# Snowmelt — Snow Melt Zones

WorldWideView Rust data-source package for `arcgis.684d8566a353.l1`.

ArcGIS FeatureServer layer 'SnowMeltZones' from 'Snowmelt'. City of Holland Snowmelt

- ArcGIS item: https://www.arcgis.com/home/item.html?id=684d8566a353438f8f54117060ce6131
- Service: https://services1.arcgis.com/QNHFBm4iXVHdb5Xv/arcgis/rest/services/Snowmelt/FeatureServer
- Layer: `SnowMeltZones` (`esriGeometryPolygon`)
- Owner: `A.Ebenstein_BPW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
