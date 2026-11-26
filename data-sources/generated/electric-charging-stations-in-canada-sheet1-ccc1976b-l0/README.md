# Electric Charging Stations in Canada — Sheet1 (esri canada)

WorldWideView Rust data-source package for `arcgis.ccc1976bb536.l0`.

ArcGIS FeatureServer layer 'Sheet1' from 'Electric Charging Stations in Canada'. Public, private and planned electric charging stations where vehicles can be charged in Canada updated daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ccc1976bb53649df8fc10c067b544bb6
- Service: https://services.arcgis.com/zmLUiqh7X11gGV2d/arcgis/rest/services/alt_fuel_stations/FeatureServer
- Layer: `Sheet1` (`esriGeometryPoint`)
- Owner: `esri_canada`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
