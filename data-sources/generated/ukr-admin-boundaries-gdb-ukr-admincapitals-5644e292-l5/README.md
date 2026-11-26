# ukr admin boundaries — ukr admincapitals

WorldWideView Rust data-source package for `arcgis.5644e292998d.l5`.

ArcGIS FeatureServer layer 'ukr_admincapitals' from 'ukr_admin_boundaries_gdb'. Ukraine administrative level 0-4 boundaries (COD-AB) dataset version 05. This dataset is structured into 4 levels: - Admin 1: 27 Oblast (Region) - Admin 2: 139 Raion (District) - Admin 3: 1769 Hromada (Community) - Admin 4: 29706 Settlement, partial coverage Note: This dataset is structured into 4 levels: - Admin 1: 27 oblast (region) with three ex

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5644e292998d4c6d944c15c68a2e8da8
- Service: https://services6.arcgis.com/OO2s4OoyCZkYJ6oE/arcgis/rest/services/ukr_admin_boundaries_gdb/FeatureServer
- Layer: `ukr_admincapitals` (`esriGeometryPoint`)
- Owner: `fa25_qk2036`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
