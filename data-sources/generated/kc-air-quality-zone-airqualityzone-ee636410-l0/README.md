# KC Air Quality Zone

WorldWideView Rust data-source package for `arcgis.ee636410b126.l0`.

ArcGIS FeatureServer layer 'AirQualityZone' from 'KC_Air Quality Zone'. Klamath County Air Quality Zone

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee636410b1264568b83d6e71a5ddc223
- Service: https://services.arcgis.com/H6Mh1bySxR4oHx6x/arcgis/rest/services/KC_AQZ/FeatureServer
- Layer: `AirQualityZone` (`esriGeometryPolygon`)
- Owner: `ewilde`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
