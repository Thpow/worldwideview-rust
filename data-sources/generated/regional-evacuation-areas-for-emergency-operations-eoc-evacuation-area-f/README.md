# Regional Evacuation Areas for Emergency Operations — EOC Evacuation Area

WorldWideView Rust data-source package for `arcgis.fd08e6a9a3dd.l0`.

ArcGIS FeatureServer layer 'EOC_Evacuation_Area' from 'Regional Evacuation Areas for Emergency Operations'. Detailed geographic data showing evacuation zones and statuses across the Regional District of Central Okanagan to support emergency response and public information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd08e6a9a3dd4e95ba8d9994811f5d6b
- Service: https://services1.arcgis.com/UQRxibT91qYLnH5x/arcgis/rest/services/EOC_Evacuation_Areas_(view)/FeatureServer
- Layer: `EOC_Evacuation_Area` (`esriGeometryPolygon`)
- Owner: `RDCO_EOC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
