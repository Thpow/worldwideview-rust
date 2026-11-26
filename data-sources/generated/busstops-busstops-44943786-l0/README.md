# BusStops (jonathan.thornton Fredericton)

WorldWideView Rust data-source package for `arcgis.44943786a01b.l0`.

ArcGIS FeatureServer layer 'BusStops' from 'BusStops'. Bus Stops for Fredericton Transit. Stops were field checked and inventoried in 2017.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44943786a01b416b8c6087146883b37e
- Service: https://services2.arcgis.com/iLWAxhpxafhOza2U/arcgis/rest/services/BusStops/FeatureServer
- Layer: `BusStops` (`esriGeometryPoint`)
- Owner: `jonathan.thornton_Fredericton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
