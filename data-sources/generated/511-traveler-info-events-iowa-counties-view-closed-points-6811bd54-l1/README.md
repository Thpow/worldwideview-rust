# 511 Traveler Info Events - Iowa Counties View — Closed Points

WorldWideView Rust data-source package for `arcgis.6811bd5464fc.l1`.

ArcGIS FeatureServer layer 'Closed_Points' from '511 Traveler Info Events - Iowa Counties View'. Data from ICEASB pulled once an hour.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6811bd5464fc46f5a7964ae9866a44ce
- Service: https://services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/511_IA_Counties_View/FeatureServer
- Layer: `Closed_Points` (`esriGeometryPoint`)
- Owner: `IowaDOT_SODA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
