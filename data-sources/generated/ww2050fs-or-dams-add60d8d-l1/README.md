# Ww2050fs — OR Dams

WorldWideView Rust data-source package for `arcgis.add60d8d415a.l1`.

ArcGIS FeatureServer layer 'OR_Dams' from 'WW2050FS'. Feature service created for use by the Walla Walla 2050 planning coordinators.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=add60d8d415a43aea92e59132f606beb
- Service: https://services.arcgis.com/6lCKYNJLvwTXqrmp/arcgis/rest/services/WW2050FS/FeatureServer
- Layer: `OR_Dams` (`esriGeometryPoint`)
- Owner: `mrak461@ecy.wa.gov_waecy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
