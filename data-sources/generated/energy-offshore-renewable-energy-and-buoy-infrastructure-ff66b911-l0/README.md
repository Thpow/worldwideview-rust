# Energy Offshore Renewable — Energy and Buoy Infrastructure

WorldWideView Rust data-source package for `arcgis.ff66b9111105.l0`.

ArcGIS FeatureServer layer 'Energy and Buoy Infrastructure' from 'Energy Offshore Renewable'. National Marine Planning Framework, web service for Chapter 15, Energy - Offshore Renewable

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff66b91111054130bfb25c86fce43b22
- Service: https://services-eu1.arcgis.com/jD89j6JX786MpRBU/arcgis/rest/services/NMPF_15_Energy_Offshore_Renewable/FeatureServer
- Layer: `Energy and Buoy Infrastructure` (`esriGeometryPoint`)
- Owner: `marineplanningadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
