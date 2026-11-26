# National Emissions Inventory (NEI) 2020 for Facility Point Sources, US EPA, OAR, OAQPS

WorldWideView Rust data-source package for `arcgis.72ed295d9f3d.l0`.

ArcGIS FeatureServer layer 'NEI2020_Facilities_March2023' from 'National Emissions Inventory (NEI) 2020 for Facility Point Sources, US EPA, OAR, OAQPS'. This point feature layer depicts Criteria Air Pollutants (CAPs), Hazardous Air Pollutants (HAPs), Greenhouse Gases (GHG), Particulate Matter (PM) Species and Components, PFAS and Other emissions as reported to EPA's 2020 National Emissions Inventory (NEI) within the United States and territories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=72ed295d9f3d41f19db72c6bc0308a7e
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/NEI2020_Facilities_March2023/FeatureServer
- Layer: `NEI2020_Facilities_March2023` (`esriGeometryPoint`)
- Owner: `OAR_OSAP_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
