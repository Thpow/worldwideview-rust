# Commercial Waterways — commercial waterway

WorldWideView Rust data-source package for `arcgis.a4940deebec8.l0`.

ArcGIS FeatureServer layer 'commercial_waterway' from 'Commercial Waterways'. Waterway network lines extracted from the USACE National Waterway Network for the Great Lakes basin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4940deebec84fb9b6afa65afcbf891d
- Service: https://services7.arcgis.com/Tk0IbKIKhaoYn5sa/arcgis/rest/services/CommercialWaterway/FeatureServer
- Layer: `commercial_waterway` (`esriGeometryPolyline`)
- Owner: `glc_esri`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
