# Sanitation Structures

WorldWideView Rust data-source package for `arcgis.cb31e10b5d57.l0`.

ArcGIS FeatureServer layer 'Sanitation Structures' from 'Sanitation Structures'. This service offers detailed geospatial data on sanitation structures across Santa Cruz County, assisting in infrastructure management and planning for the public sanitation network.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb31e10b5d574264bf4a94f54611cc5b
- Service: https://services1.arcgis.com/jJfZghspGKh8J9Jm/arcgis/rest/services/Sanitation_Structures/FeatureServer
- Layer: `Sanitation Structures` (`esriGeometryPoint`)
- Owner: `SantaCruzCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
