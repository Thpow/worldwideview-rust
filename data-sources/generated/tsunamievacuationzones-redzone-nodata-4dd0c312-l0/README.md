# Tsunami Evacuation Zones — RedZone NoData

WorldWideView Rust data-source package for `arcgis.4dd0c312b2c7.l0`.

ArcGIS FeatureServer layer 'RedZone_NoData' from 'TsunamiEvacuationZones'. Tsunami Evacuation Zones

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4dd0c312b2c743259d65d7952a5303ff
- Service: https://services1.arcgis.com/ysqWABlYAPsirBVh/arcgis/rest/services/TsunamiEvacuationZones/FeatureServer
- Layer: `RedZone_NoData` (`esriGeometryPolygon`)
- Owner: `NT_CDEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
