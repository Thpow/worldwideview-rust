# Outside Citywide Public Space Data and Analyses — Public Space Seattle EntryPts

WorldWideView Rust data-source package for `arcgis.8159ecd9ad63.l2`.

ArcGIS FeatureServer layer 'PublicSpaceSeattle_EntryPts' from 'Outside Citywide Public Space Data and Analyses'. Comprehensive inventory of all public space in Seattle, and priority analysis that assigns each block group a very high to very low priority ranking for new public space investments (park or trail improvements or expansions, new public space acquisitions, green infrastructure, new playgrounds or amenities, etc).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8159ecd9ad63467fb249a2e4520173e4
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Outside_Citywide_Public_Space_Data_and_Analyses_WFL1/FeatureServer
- Layer: `PublicSpaceSeattle_EntryPts` (`esriGeometryPoint`)
- Owner: `Planning_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
