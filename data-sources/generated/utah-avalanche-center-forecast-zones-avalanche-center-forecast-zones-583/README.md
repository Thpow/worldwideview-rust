# Utah Avalanche Center Forecast Zones

WorldWideView Rust data-source package for `arcgis.583c0f4888d4.l0`.

ArcGIS FeatureServer layer 'avalanche_center_forecast_zones' from 'Utah Avalanche Center Forecast Zones'. Polygon dataset of zones used by the Utah Avalanche Center to issue avalanche condition forecasts in Utah.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=583c0f4888d44f0a90791282b2a69829
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/recreation_avalanche_center_forecast_zones/FeatureServer
- Layer: `avalanche_center_forecast_zones` (`esriGeometryPolygon`)
- Owner: `UtahAGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
