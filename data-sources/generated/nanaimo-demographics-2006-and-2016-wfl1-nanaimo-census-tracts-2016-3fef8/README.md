# Nanaimo Census Tracts 2016

WorldWideView Rust data-source package for `arcgis.3fef82bf8a52.l0`.

ArcGIS FeatureServer layer 'Nanaimo Census Tracts 2016' from 'Nanaimo_Demographics_2006_and_2016_WFL1'. A selection of Nanaimo demographics from 2006 and 2016, including trends, compiled and analyzed by Courteney Davenport and Bev Martyn for the VIU ADGISA program and the City of Nanaimo.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3fef82bf8a524b47b6fcdc8094f715ab
- Service: https://services3.arcgis.com/UIDEa9S9iqq5orpE/arcgis/rest/services/Nanaimo_Demographics_2006_and_2016_WFL1/FeatureServer
- Layer: `Nanaimo Census Tracts 2016` (`esriGeometryPolygon`)
- Owner: `VIUBev`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
