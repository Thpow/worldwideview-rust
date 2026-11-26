# PNW Planned Rx Polygon Public — Planned Rx Polygon

WorldWideView Rust data-source package for `arcgis.d6f25cf17a3b.l1`.

ArcGIS FeatureServer layer 'Planned_Rx_Polygon' from 'PNW_Planned_Rx_Polygon_Public'. PNW planned Rx polygons represents the current, active, planned, and completed prescribed fire units within Region 06. Landscape managers are responsible for the updating and publishing of the current correct data as it pertains to operations out in the field. Data within this layer will be used for notification purposes for the public, smoke infor

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d6f25cf17a3b474281800eb4970bb7d2
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/PNW_Planned_Rx_Polygon_Public/FeatureServer
- Layer: `Planned_Rx_Polygon` (`esriGeometryPolygon`)
- Owner: `USFSRegion06`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
