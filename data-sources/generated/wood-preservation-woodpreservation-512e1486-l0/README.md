# Wood Preservation

WorldWideView Rust data-source package for `arcgis.512e1486bb17.l0`.

ArcGIS FeatureServer layer 'WoodPreservation' from 'Wood Preservation'. Primary Industrial Sector: Wood Preservation

- ArcGIS item: https://www.arcgis.com/home/item.html?id=512e1486bb174e10bad175a922ad610f
- Service: https://services6.arcgis.com/03MR8HUhdfOictmm/arcgis/rest/services/WoodPreservation/FeatureServer
- Layer: `WoodPreservation` (`esriGeometryPoint`)
- Owner: `gis_EDPAadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
