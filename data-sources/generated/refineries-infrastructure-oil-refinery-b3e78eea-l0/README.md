# Refineries Infrastructure — OIL Refinery

WorldWideView Rust data-source package for `arcgis.b3e78eead652.l0`.

ArcGIS FeatureServer layer 'OIL_REFINERY' from 'Refineries  Infrastructure'. This dataset is created as part of a contract with the BOEMRE to examine a wide range of energy infrastructure assets along the GOM that supports, or is supported by, offshore oil and gas production.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3e78eead6524066b17db50df28a050a
- Service: https://services5.arcgis.com/g7OtfotLzNoMMSUp/arcgis/rest/services/Refineries__Infrastructure/FeatureServer
- Layer: `OIL_REFINERY` (`esriGeometryPoint`)
- Owner: `coatsl@mms.gov_BOBSON`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
