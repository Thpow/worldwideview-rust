# Clackamas Wildfires — Lightning Fires (acres)

WorldWideView Rust data-source package for `arcgis.a3cd0bc8dcbf.l0`.

ArcGIS FeatureServer layer 'Lightning Fires (acres)' from 'Clackamas Wildfires'. Location of wildfires (1992 - 2015) within a 30-mile buffer around the Clackamas River watershed outsie Portland, OR. Symbols represent the size of the fire but not the actual fire perimeter or shape. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3cd0bc8dcbf4ff8bf4195f81c447a80
- Service: https://services2.arcgis.com/6Miy5NqQWjMYTGFY/arcgis/rest/services/CWF_overview/FeatureServer
- Layer: `Lightning Fires (acres)` (`esriGeometryPoint`)
- Owner: `mcevoy2_pdxedu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
