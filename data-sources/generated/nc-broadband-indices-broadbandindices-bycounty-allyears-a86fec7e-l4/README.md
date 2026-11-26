# NC Broadband Indices — Broadband Indices ByCounty Allyears

WorldWideView Rust data-source package for `arcgis.a86fec7e0e8e.l4`.

ArcGIS FeatureServer layer 'BroadbandIndices_ByCounty_ALLYEARS' from 'NC_Broadband_Indices'. Data by County and Census Tract on Broadband Availability and Adoption. The Availability Index is created by combining several data variables on households and internet availability to score whether an area will have access to adequate internet service. The Adoption Index combines demographics and household information to determine the rate of subs

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a86fec7e0e8e453d88ffd0408c822ccd
- Service: https://services5.arcgis.com/mSDBiLWaIfH92NqI/arcgis/rest/services/NC_Broadband_Indices/FeatureServer
- Layer: `BroadbandIndices_ByCounty_ALLYEARS` (`esriGeometryPolygon`)
- Owner: `bdshelton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
