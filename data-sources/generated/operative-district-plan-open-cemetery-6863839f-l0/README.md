# Operative District Plan — Open Cemetery

WorldWideView Rust data-source package for `arcgis.6863839ff9a0.l0`.

ArcGIS FeatureServer layer 'Open Cemetery' from 'Operative District Plan'. The first generation of the Operative District Plan. This data was used to create PDF maps, which were the authoritative version.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6863839ff9a04e2b979e2300005ea690
- Service: https://services1.arcgis.com/9YyqaQtDdDR8tupG/arcgis/rest/services/Operative_District_Plan/FeatureServer
- Layer: `Open Cemetery` (`esriGeometryPoint`)
- Owner: `QLDCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
