# Navaid — DME

WorldWideView Rust data-source package for `arcgis.fc84ff89d85a.l0`.

ArcGIS FeatureServer layer 'DME' from 'Navaid'. Navaids within the Dutch FIR.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc84ff89d85a4fc1a520badded5ce035
- Service: https://services-eu1.arcgis.com/OtUwzhpKSdeXgRIB/arcgis/rest/services/Navaid/FeatureServer
- Layer: `DME` (`esriGeometryPoint`)
- Owner: `LVNL_algemeen`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
