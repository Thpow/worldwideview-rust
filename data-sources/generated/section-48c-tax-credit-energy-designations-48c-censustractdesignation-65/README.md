# Section 48C Tax Credit Energy Designations — 48C Census Tract Designation

WorldWideView Rust data-source package for `arcgis.651009970411.l5`.

ArcGIS FeatureServer layer '48C_CensusTractDesignation' from 'Section 48C Tax Credit Energy Designations'. This service maps census tract designations related to the Section 48C tax credit, providing detailed geographic and attribute data for areas eligible for economic development incentives across the United States. This data is sourced from the US Department of Energy and the symbology has been configured to distinguish between designations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6510099704114d9392b8ced31f0d179e
- Service: https://services6.arcgis.com/BAJNi3EgCdtQ1BCG/arcgis/rest/services/Section_48C_Tax_Credit_Designation/FeatureServer
- Layer: `48C_CensusTractDesignation` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
