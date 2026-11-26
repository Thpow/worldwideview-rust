# Lake Tahoe Boundary — Lake Tahoe Boundary polygons

WorldWideView Rust data-source package for `arcgis.d864246b4feb.l0`.

ArcGIS FeatureServer layer 'LakeTahoeBoundary_polygons' from 'LakeTahoeBoundary'. This feature layer represents the boundary of Lake Tahoe and was reproduced from a service provided by the Tahoe Regional Planning Agency and the https://data-trpa.opendata.arcgis.com/ data hub.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d864246b4feb444cbccb19d8117aea7c
- Service: https://services3.arcgis.com/aogSfRJCHNPulIe6/arcgis/rest/services/LakeTahoeBoundary/FeatureServer
- Layer: `LakeTahoeBoundary_polygons` (`esriGeometryPolygon`)
- Owner: `Robyn.Gingerich@dds.ca.gov_DDS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
