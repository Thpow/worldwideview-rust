# Antarctica — Antarctic Icebergs 2023

WorldWideView Rust data-source package for `arcgis.3688ea79cefe.l0`.

ArcGIS FeatureServer layer 'Antarctic Icebergs 2023' from 'Antarctica_WFL1'. This is a map of Antarctica examining the spatial and temporal interactions of biodiversity, geopolitics, and ice. The layers include penguin distribution and abundance, whale distribution, vessel tracking, territorial claims by country, icebergs, and sea ice extent. The penguin and sea ice extent layers are displayed temporally as well as spatiall

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3688ea79cefe4d5b950db5278b2bda27
- Service: https://services1.arcgis.com/jOKMO9vKmc98J4JC/arcgis/rest/services/Antarctica_WFL1/FeatureServer
- Layer: `Antarctic Icebergs 2023` (`esriGeometryPoint`)
- Owner: `erlawrence@middlebury.edu_middlebury`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
