# Public Chargers (as of March 13, 2025)

WorldWideView Rust data-source package for `arcgis.cc646bb5050d.l0`.

ArcGIS FeatureServer layer 'public_chargers_afdc_20250313' from 'Public Chargers (as of March 13, 2025)'. Public electric vehicle charging stations in California as of March 13, 2025. Data downloaded from the U.S. Department of Energy's Alternative Fuels Data Center, available at https://afdc.energy.gov/stations#/find/nearest. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc646bb5050d4276a7283612c7a24228
- Service: https://services3.arcgis.com/bWPjFyq029ChCGur/arcgis/rest/services/public_chargers_afdc_20250313/FeatureServer
- Layer: `public_chargers_afdc_20250313` (`esriGeometryPoint`)
- Owner: `THoang_CAEnergy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
