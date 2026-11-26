# USA Billion Dollar Disasters — USA States Disaster Frequency

WorldWideView Rust data-source package for `arcgis.9408b24fb0b6.l1`.

ArcGIS FeatureServer layer 'USA States Disaster Frequency' from 'USA Billion Dollar Disasters'. Event frequency and cost statistics from NOAA for billion dollar disasters from 1980-2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9408b24fb0b647be8658130028587533
- Service: https://services3.arcgis.com/0Fs3HcaFfvzXvm7w/arcgis/rest/services/USA_Billion_Dollar_Disasters_view/FeatureServer
- Layer: `USA States Disaster Frequency` (`esriGeometryPolygon`)
- Owner: `maps_nationalclimate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
