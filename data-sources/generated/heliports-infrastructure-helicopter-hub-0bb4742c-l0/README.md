# Heliports Infrastructure — Helicopter HUB

WorldWideView Rust data-source package for `arcgis.0bb4742c1753.l0`.

ArcGIS FeatureServer layer 'HELICOPTER_HUB' from 'Heliports  Infrastructure'. This dataset is created as part of a contract with the BOEMRE to examine a wide range of energy infrastructure assets along the GOM that supports, or is supported by, offshore oil and gas production.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0bb4742c175340bf801b0947ccf057ef
- Service: https://services5.arcgis.com/g7OtfotLzNoMMSUp/arcgis/rest/services/Heliports__Infrastructure/FeatureServer
- Layer: `HELICOPTER_HUB` (`esriGeometryPoint`)
- Owner: `coatsl@mms.gov_BOBSON`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
