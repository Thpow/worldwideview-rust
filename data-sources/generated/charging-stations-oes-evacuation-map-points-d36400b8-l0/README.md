# Charging Stations — OES Evacuation Map Points

WorldWideView Rust data-source package for `arcgis.d36400b87a8c.l0`.

ArcGIS FeatureServer layer 'OES Evacuation Map Points' from 'Charging_Stations'. Public layer for charging stations per OES EOC mapping. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d36400b87a8c4208a289cf502a2cc4d9
- Service: https://services2.arcgis.com/nOGTdfb4kF4dZljH/arcgis/rest/services/Charging_Stations/FeatureServer
- Layer: `OES Evacuation Map Points` (`esriGeometryPoint`)
- Owner: `GISAdmin_MontereyCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
