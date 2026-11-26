# Landslide Deposit

WorldWideView Rust data-source package for `arcgis.53e403750c6f.l21`.

ArcGIS FeatureServer layer 'Landslide Deposit' from 'Landslide Deposit'. These data were produced to provide attribute and spatial information on landslides in Washington State. This data is non-regulatory and is intended for informational purposes. It may not be suitable for legal, engineering, forestry, or surveying purposes; but it is intended to assist planners, homeowners, regulators, and others by identifying area

- ArcGIS item: https://www.arcgis.com/home/item.html?id=53e403750c6f42fb98803ee7ed12276e
- Service: https://services3.arcgis.com/uKh72TYBlxpm42Cm/arcgis/rest/services/Landslide_Deposit/FeatureServer
- Layer: `Landslide Deposit` (`esriGeometryPolygon`)
- Owner: `SkamaniaGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
