# StoryMap Lab

WorldWideView Rust data-source package for `arcgis.e68693647a24.l0`.

ArcGIS FeatureServer layer 'StoryMap_Lab' from 'StoryMap_Lab'. These are the succesful suicide terrorism attacks that occured in Iraq between 2013 and 2016.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e68693647a2448f5a4de8bfc0bea14e0
- Service: https://services1.arcgis.com/Ezk9fcjSUkeadg6u/arcgis/rest/services/StoryMap_Lab/FeatureServer
- Layer: `StoryMap_Lab` (`esriGeometryPoint`)
- Owner: `kevinmcgean_uagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
