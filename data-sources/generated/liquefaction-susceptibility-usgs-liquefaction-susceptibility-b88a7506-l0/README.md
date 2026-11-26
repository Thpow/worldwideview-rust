# usgs liquefaction susceptibility

WorldWideView Rust data-source package for `arcgis.b88a7506b305.l0`.

ArcGIS FeatureServer layer 'usgs_liquefaction_susceptibility' from 'Liquefaction Susceptibility'. Delineation of different types and ages of Quaternary deposits and their susceptibility to liquefaction. Provides a framework for the architecture and history of the Quaternary sedimentary basins, which is used in estimating earthquake shaking.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b88a7506b3054189b2cbd475371b1199
- Service: https://services3.arcgis.com/i2dkYWmb4wHvYPda/arcgis/rest/services/usgs_liquefaction_susceptibility/FeatureServer
- Layer: `usgs_liquefaction_susceptibility` (`esriGeometryPolygon`)
- Owner: `orgData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
