# USA Intl Airports

WorldWideView Rust data-source package for `arcgis.3b0bf3eb6c5b.l0`.

ArcGIS FeatureServer layer 'USA Intl Airports' from 'USA Intl Airports'. U.S. National Atlas Airports represents airports in the United States, Puerto Rico, and U.S. Virgin Islands with airport passenger enplanements of greater than or equal to 250 passengers per year.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b0bf3eb6c5b4272b26c776a42e862b4
- Service: https://services2.arcgis.com/6Miy5NqQWjMYTGFY/arcgis/rest/services/USA_Intl_Airports/FeatureServer
- Layer: `USA Intl Airports` (`esriGeometryPoint`)
- Owner: `mgersh_pdxedu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
