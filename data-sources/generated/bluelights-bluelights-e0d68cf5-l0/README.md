# BlueLights (ccharping waynestate GIS)

WorldWideView Rust data-source package for `arcgis.e0d68cf5667d.l0`.

ArcGIS FeatureServer layer 'BlueLights' from 'BlueLights'. Campus blue light stanchions

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e0d68cf5667d417ea2a3561805dd9501
- Service: https://services2.arcgis.com/6luuUoENRhtlTjOc/arcgis/rest/services/BlueLights/FeatureServer
- Layer: `BlueLights` (`esriGeometryPoint`)
- Owner: `ccharping_waynestateGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
