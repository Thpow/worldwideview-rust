# Puget Sound ENC — Offshore Installations P

WorldWideView Rust data-source package for `arcgis.2275db76e6e7.l1`.

ArcGIS FeatureServer layer 'OffshoreInstallationsP' from 'Puget Sound ENC Feature Layer'. NOAA S-57 ENC datasets published from the ArcGIS Maritime geodatabase as a feature layer. This is set for public use in order to support various demonstrations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2275db76e6e747f287eb9063cb48e0ab
- Service: https://services.arcgis.com/9WwUuY7dz0Ulzqa5/arcgis/rest/services/Field_Maps_ENC/FeatureServer
- Layer: `OffshoreInstallationsP` (`esriGeometryPoint`)
- Owner: `EsriMaritime`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
