# Street Addresses: Addresses

WorldWideView Rust data-source package for `arcgis.79e22456f75c.l0`.

ArcGIS FeatureServer layer 'Addresses' from 'Street Addresses'. This layer contains electoral addresses in the Queenstown Lakes District, as per the NZ Address layer in the LINZ Data Service

- ArcGIS item: https://www.arcgis.com/home/item.html?id=79e22456f75c4f2db196435d6ea2e8b6
- Service: https://services1.arcgis.com/9YyqaQtDdDR8tupG/arcgis/rest/services/Street_Addresses/FeatureServer
- Layer: `Addresses` (`esriGeometryPoint`)
- Owner: `QLDCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
