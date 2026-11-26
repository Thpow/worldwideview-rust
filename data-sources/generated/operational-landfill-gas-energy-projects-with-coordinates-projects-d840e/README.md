# Operational Landfill Gas Energy Projects with Coordinates — Projects

WorldWideView Rust data-source package for `arcgis.d840ee5e49af.l0`.

ArcGIS FeatureServer layer 'Projects' from 'Operational Landfill Gas Energy Projects with Coordinates'. Data published by the U.S. EPA Landfill Methane Outreach Program (LMOP) that shows currently operational landfill gas (LFG) energy projects listed in the LMOP Database having latitude and longitude coordinates. Data from the LMOP Database are available at https://www.epa.gov/lmop/lmop-landfill-and-project-database. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d840ee5e49af490fbadec3a59372e645
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/LMOP_Projects/FeatureServer
- Layer: `Projects` (`esriGeometryPoint`)
- Owner: `laepli_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
