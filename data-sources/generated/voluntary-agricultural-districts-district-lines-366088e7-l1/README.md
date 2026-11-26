# Voluntary Agricultural Districts — District Lines

WorldWideView Rust data-source package for `arcgis.366088e7813d.l1`.

ArcGIS FeatureServer layer 'District_Lines' from 'Voluntary Agricultural Districts'. Voluntary agricultural district parcels boundaries and associated 1/2 mile buffer for Cherokee County, North Carolina.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=366088e7813d4a5e9a1d570d8a92ff32
- Service: https://services5.arcgis.com/UmQCfTNQbyTzAV5N/arcgis/rest/services/Voluntary_Agriculture_Districts/FeatureServer
- Layer: `District_Lines` (`esriGeometryPolyline`)
- Owner: `tslovin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
