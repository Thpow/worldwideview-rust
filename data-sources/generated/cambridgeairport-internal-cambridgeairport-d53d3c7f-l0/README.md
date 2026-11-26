# Cambridge Airport Internal — Cambridge Airport

WorldWideView Rust data-source package for `arcgis.d53d3c7f0f63.l0`.

ArcGIS FeatureServer layer 'CambridgeAirport' from 'CambridgeAirport_Internal'. This feature class is designed to show the zoning for the Cambridge Airport.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d53d3c7f0f6349f2ace5faed798c8bd8
- Service: https://gis.co.isanti.mn.us/arcgis/rest/services/Zoning/CambridgeAirport_Internal/FeatureServer
- Layer: `CambridgeAirport` (`esriGeometryPolygon`)
- Owner: `NateKirkwold`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
