# Coastline

WorldWideView Rust data-source package for `arcgis.a7bbfb872e6a.l0`.

ArcGIS FeatureServer layer 'Coastline' from 'Coastline'. Howe Sound coastline as capture at 5000 scale from satellite image. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a7bbfb872e6a48d69fc5ba3ef35f2437
- Service: https://services9.arcgis.com/rLkpFp1GxgPDr9HL/arcgis/rest/services/Coastline/FeatureServer
- Layer: `Coastline` (`esriGeometryPolyline`)
- Owner: `dsfgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
