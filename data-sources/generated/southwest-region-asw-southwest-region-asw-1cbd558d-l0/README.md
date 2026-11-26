# Southwest Region (ASW)

WorldWideView Rust data-source package for `arcgis.1cbd558d875a.l0`.

ArcGIS FeatureServer layer 'Southwest_Region_(ASW)' from 'Southwest Region (ASW)'. This dataset shows Federal Aviation Administration Obstructions Evaluation & Airport Airspace Analysis (OE/AAA) data for the Southwestern, USA region (ASW) for all available years as listed on the FAA's website.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1cbd558d875a437180b6bdba3b0efc2a
- Service: https://services3.arcgis.com/9qwvS1n4cVxICITx/arcgis/rest/services/Southwest_Region_(ASW)/FeatureServer
- Layer: `Southwest_Region_(ASW)` (`esriGeometryPoint`)
- Owner: `DEAINCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
