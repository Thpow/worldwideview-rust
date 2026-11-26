# PEP — PEP Drywells

WorldWideView Rust data-source package for `arcgis.cbfd5d7e11bb.l0`.

ArcGIS FeatureServer layer 'PEP Drywells' from 'PEP'. Layers for the Internal GIS use in the Experience builder application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cbfd5d7e11bb42b3a646f469b48241e7
- Service: https://services8.arcgis.com/tS4eRiayKe3wR5Ha/arcgis/rest/services/PEP/FeatureServer
- Layer: `PEP Drywells` (`esriGeometryPoint`)
- Owner: `gis_Riverhead`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
