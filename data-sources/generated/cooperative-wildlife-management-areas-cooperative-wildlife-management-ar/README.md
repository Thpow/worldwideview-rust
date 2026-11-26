# Cooperative Wildlife Management Areas

WorldWideView Rust data-source package for `arcgis.625c0424437c.l300`.

ArcGIS FeatureServer layer 'Cooperative Wildlife Management Areas' from 'Cooperative Wildlife Management Areas'.  Cooperative Wildlife Management Areas (400 areas) are cooperative properties where public access for hunting is permitted and the property is partially managed by the Pennsylvania Game Commission with habitat improvement projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=625c0424437c408dbf7986be117e609d
- Service: https://services1.arcgis.com/k8yxvICm95iIFicb/arcgis/rest/services/Cooperative_Wildlife_Management_Areas/FeatureServer
- Layer: `Cooperative Wildlife Management Areas` (`esriGeometryPolygon`)
- Owner: `PAGameCommissionGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
