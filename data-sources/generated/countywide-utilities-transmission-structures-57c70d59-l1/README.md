# Countywide Utilities — Transmission Structures

WorldWideView Rust data-source package for `arcgis.57c70d59fdcb.l1`.

ArcGIS FeatureServer layer 'Transmission Structures' from 'Countywide Utilities'. The representations of countywide utilities including; electricity & telephone coverage areas, liquid & gas pipelines and broadband fiber cable.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57c70d59fdcb4ee6bc505e677134e2ff
- Service: https://gis.renvillecountymn.gov/arcgis/rest/services/CountywideUtilities/FeatureServer
- Layer: `Transmission Structures` (`esriGeometryPoint`)
- Owner: `RenvilleCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
