# Soil Permits — Soilperm

WorldWideView Rust data-source package for `arcgis.fc6ce8837e81.l0`.

ArcGIS FeatureServer layer 'SOILPERM' from 'Soil_Permits'. The purpose of this data set is to provide a geographic representation of the location of sites that have received a permit or Certificate of Approval from the UST Section, under the Petroleum Contaminated Soil Remediation Permit Program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc6ce8837e8146f3aa2df5db90c3bb31
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/Soil_Permits/FeatureServer
- Layer: `SOILPERM` (`esriGeometryPoint`)
- Owner: `BNByers1_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
