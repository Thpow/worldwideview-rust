# Parks Recreation Facilities — Birding Trail Location

WorldWideView Rust data-source package for `arcgis.7c0ba695f698.l0`.

ArcGIS FeatureServer layer 'Birding Trail Location' from 'Parks_Recreation_Facilities'. This map is a compilation of the parks and recreation facilities throughout the City of Seabrook. All of the facility locations were collected using handheld GPS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c0ba695f69841779affb0110fdb82b1
- Service: https://services5.arcgis.com/KkzTh8g0dTwlw3DH/arcgis/rest/services/Parks_Recreation_Facilities/FeatureServer
- Layer: `Birding Trail Location` (`esriGeometryPoint`)
- Owner: `rpeterson_seabrooktx`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
