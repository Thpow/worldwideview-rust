# Taxing Districts TAG — Tax District Boundary (TAGS)

WorldWideView Rust data-source package for `arcgis.bd506b1b5fb5.l0`.

ArcGIS FeatureServer layer 'Tax District Boundary (TAGS)' from 'TaxingDistricts_TAG'. Taxing District boundaries were created by dissolving the TAG data from all parcels - creating continuous areas defined by the same TAG (taxing district). Categories defined for each taxing district were then joined (hospital, fire, etc.).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd506b1b5fb54a7baaa5032a3676fece
- Service: https://services6.arcgis.com/ikurHvtarxfN6u3u/arcgis/rest/services/TaxingDistricts/FeatureServer
- Layer: `Tax District Boundary (TAGS)` (`esriGeometryPolygon`)
- Owner: `gis_valley_county_2016`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
