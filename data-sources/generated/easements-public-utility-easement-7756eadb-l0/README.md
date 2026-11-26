# Easements — Public Utility Easement

WorldWideView Rust data-source package for `arcgis.7756eadb85a2.l0`.

ArcGIS FeatureServer layer 'Public Utility Easement' from 'Easements'. Easements in the City of Pflugerville, TX.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7756eadb85a24f38a6268c9d2f856b72
- Service: https://maps.pflugervilletx.gov/arcgis/rest/services/Engineering/Easements/FeatureServer
- Layer: `Public Utility Easement` (`esriGeometryPolygon`)
- Owner: `MatthewTee`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
