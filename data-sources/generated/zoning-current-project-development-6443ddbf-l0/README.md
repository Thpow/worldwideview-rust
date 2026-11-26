# Zoning — Current Project Development

WorldWideView Rust data-source package for `arcgis.6443ddbf5161.l0`.

ArcGIS FeatureServer layer 'Current Project Development' from 'Zoning'. City of Fort Pierce Zoning Data for Use in Web Applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6443ddbf51614f67afd260f9407a2176
- Service: https://services1.arcgis.com/oDRzuf2MGmdEHAbQ/arcgis/rest/services/Zoning/FeatureServer
- Layer: `Current Project Development` (`esriGeometryPoint`)
- Owner: `FtPierceGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
