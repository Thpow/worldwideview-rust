# Greenways — Recreation Facility

WorldWideView Rust data-source package for `arcgis.03ff718a97ab.l0`.

ArcGIS FeatureServer layer 'Recreation Facility' from 'Greenways'. Use this map to learn about recreational opportunities in Wake Forest, NC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03ff718a97ab4bb998403160581993f8
- Service: https://services1.arcgis.com/gqTCvanrwF2z2HEu/arcgis/rest/services/Greenways/FeatureServer
- Layer: `Recreation Facility` (`esriGeometryPoint`)
- Owner: `twfgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
