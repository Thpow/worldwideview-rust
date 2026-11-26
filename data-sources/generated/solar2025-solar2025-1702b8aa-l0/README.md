# solar2025

WorldWideView Rust data-source package for `arcgis.1702b8aaa3d1.l0`.

ArcGIS FeatureServer layer 'solar2025' from 'solar2025'. Downloaded from https://gis-fema.hub.arcgis.com/datasets/b063316fac7345dba4bae96eaa813b2f/about by FracTracker Alliance. November 2025. This feature layer, utilizing data from the Energy Information Administration (EIA), depicts all operable electric generating plants by energy source in the U.S. This includes plants that are operating, on standby,

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1702b8aaa3d1477b8d41ed9b5603401a
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/solar2025/FeatureServer
- Layer: `solar2025` (`esriGeometryPoint`)
- Owner: `FTKaren`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
