# Dissolved Fire Perimeters for Eaton and Palisades Regions — FirePerims merged

WorldWideView Rust data-source package for `arcgis.42a60237dd20.l0`.

ArcGIS FeatureServer layer 'FirePerims_merged' from 'Dissolved Fire Perimeters for Eaton and Palisades Regions'. This service provides dissolved fire perimeter boundaries for the Eaton and Palisades areas, useful for fire impact assessment and regional planning.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42a60237dd20467284dc30775b53000c
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Eaton_and_Palisades_Dissolved_Fire_Perimeters/FeatureServer
- Layer: `FirePerims_merged` (`esriGeometryPolygon`)
- Owner: `RyThomas@dpw.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
