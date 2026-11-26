# Settlement Development Areas — Settlement Development Areas LDP

WorldWideView Rust data-source package for `arcgis.791282bed827.l0`.

ArcGIS FeatureServer layer 'Settlement Development Areas LDP' from 'Settlement Development Areas'. Settlement Development Areas in the adopted Highland Council Local Development Plans (excludes Badenoch & Strathspey area for which the Cairngorm National Park is the Planning Authority).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=791282bed8274d5799578a1b1459542c
- Service: https://services1.arcgis.com/MfbPb778y5QTu2Wv/arcgis/rest/services/SettlementDevelopmentAreas/FeatureServer
- Layer: `Settlement Development Areas LDP` (`esriGeometryPolygon`)
- Owner: `devplans02`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
