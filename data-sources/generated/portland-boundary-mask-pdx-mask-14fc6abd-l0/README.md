# Portland Boundary Mask — PDX mask

WorldWideView Rust data-source package for `arcgis.14fc6abdac8a.l0`.

ArcGIS FeatureServer layer 'PDX_mask' from 'Portland Boundary Mask'. Mask of City of Portland intended to highlight Portland area for cartographic purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=14fc6abdac8a4334bc649e6906c9c90c
- Service: https://services.arcgis.com/quVN97tn06YNGj9s/arcgis/rest/services/pdx_mask/FeatureServer
- Layer: `PDX_mask` (`esriGeometryPolygon`)
- Owner: `PBOT_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
