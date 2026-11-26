# geologyforfeatures — fall line

WorldWideView Rust data-source package for `arcgis.94169e756b89.l1`.

ArcGIS FeatureServer layer 'fall_line' from 'geologyforfeatures'. Layers dealing with the geology of Virginia for exploration by Earth Science students

- ArcGIS item: https://www.arcgis.com/home/item.html?id=94169e756b89438aa502a633e078a29f
- Service: https://services1.arcgis.com/7nyQeu9yVYGEprbT/arcgis/rest/services/geologyforfeatures/FeatureServer
- Layer: `fall_line` (`esriGeometryPolyline`)
- Owner: `vbcpsgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
